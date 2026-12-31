//! Interlinear reading: the words of one version in columns, with what stands behind each word.
//!
//! The first version gives the columns, in its own order, and no text of it is dropped. Under each
//! word stand the words of the other versions that carry the same Strong's number in the
//! corresponding verse, matched as STEP does (`InterlinearProviderImpl` and
//! `MultiInterlinearProviderImpl`):
//!
//! - a number takes the next word of the other version with that number that is not yet used;
//! - among several numbers on one tagged word, STEP's `H9xxx` and `H413` are left out;
//! - `H853` and `H854` are never matched; in a translation they show `[the]`, and a few common
//!   Hebrew words with no counterpart show a bracketed English word;
//! - a word the module splits over several places (`H0`, or one of the numbers left out above) is
//!   joined with `, `.
//!
//! One difference from STEP: punctuation at the start of the untagged text before a matched word
//! belongs to the word before it, so it is not carried into this column.

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, VecDeque};

use jsword_rs::mapping::map_verse;
use jsword_rs::osis::Node;
use jsword_rs::reference::VerseKey;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::compare::{self, Agreement, Difference};
use crate::error::{Error, ErrorCode, Result};
use crate::library::Library;
use crate::reading::{check_place, name_of, read_err, Handle, Place, MAX_VERSIONS};
use crate::study::{StrongsLanguage, StrongsNumber, STEP_LEXICON};
use crate::view::{self, Block, Inline, Mark};
use crate::ParallelPane;

/// One column: a tagged word of the first version, or the text between two of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InterlinearColumn {
    /// The first version's text.
    pub top: Vec<Inline>,
    /// The matching words of each other version, in the order of the panes after the first.
    /// Empty when a version has none.
    pub under: Vec<String>,
    /// The dictionary forms of the word's numbers, from the lexicons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub original: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub transliteration: Option<String>,
    /// The module's morphology codes.
    pub grammar: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InterlinearVerse {
    /// The verse number (`3`), empty for what stands before verse 1.
    pub label: String,
    /// The headings before the verse's text that are not part of it.
    pub headings: Vec<Block>,
    pub columns: Vec<InterlinearColumn>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InterlinearPane {
    pub pane: ParallelPane,
    /// The chapter carries Strong's numbers in this version.
    pub word_data: bool,
    /// Most words this version shares with the first carry other numbers: they may be wrong.
    pub numbers_suspect: bool,
}

/// A chapter word by word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InterlinearChapter {
    pub book: String,
    pub book_name: String,
    pub chapter: u32,
    pub title: String,
    pub previous: Option<Place>,
    pub next: Option<Place>,
    pub panes: Vec<InterlinearPane>,
    pub verses: Vec<InterlinearVerse>,
}

/// A number as it is matched: without padding, keeping an extension letter.
type Key = (StrongsLanguage, u32, Option<char>);

fn key_of(n: StrongsNumber) -> Key {
    (n.language, n.number, n.suffix)
}

const OBJECT_MARKERS: [u32; 2] = [853, 854];

/// STEP's words for common Hebrew words that a translation does not render.
fn fill_in(n: StrongsNumber) -> Option<&'static str> {
    if n.language != StrongsLanguage::Hebrew || n.suffix.is_some() {
        return None;
    }
    Some(match n.number {
        853 | 854 => "[the]",
        1961 => "[to be]",
        3588 | 834 => "[that]",
        996 => "[between]",
        413 => "[to]",
        3605 | 3606 => "[all]",
        5921 => "[on]",
        4480 => "[from]",
        3651 => "[thus]",
        _ => return None,
    })
}

/// Whether a language is one the Bible was written in: its words are not filled in.
fn is_original(language: &str) -> bool {
    let primary = language.split('-').next().unwrap_or(language);
    ["he", "hbo", "grc"]
        .iter()
        .any(|c| primary.eq_ignore_ascii_case(c))
}

/// A word of another version, waiting to be placed.
#[derive(Debug, Clone)]
struct Found {
    text: String,
    before: String,
    partial: bool,
}

/// The tagged words of another version, by number and verse, in their order.
#[derive(Default)]
struct Words {
    by_place: HashMap<(Key, u32), VecDeque<Found>>,
}

impl Words {
    fn add_verse(&mut self, ordinal: u32, blocks: &[Block]) {
        // Untagged text is carried only within its own block: a psalm's title is not.
        for block in blocks {
            let mut before = String::new();
            for inline in flatten(std::slice::from_ref(block), Readings::All) {
                match inline {
                    Inline::Word {
                        strongs, children, ..
                    } if !strongs.is_empty() => {
                        let text = plain(children);
                        // A word inside such an element takes no text from outside it.
                        let lead = if is_inside_element(children) {
                            String::new()
                        } else {
                            let lead = before.trim_start_matches(is_punctuation).to_owned();
                            before.clear();
                            lead
                        };
                        self.add_word(ordinal, strongs, text.trim(), &lead);
                    }
                    // Words the translators added stand in an element of their own, which
                    // STEP does not read.
                    Inline::Text { text, marks } if !marks.iter().any(|m| is_element(*m)) => {
                        before.push_str(text);
                    }
                    Inline::Break => before.push(' '),
                    _ => {}
                }
            }
        }
    }

    fn add_word(&mut self, ordinal: u32, strongs: &[String], text: &str, before: &str) {
        let parsed: Vec<Option<StrongsNumber>> =
            strongs.iter().map(|s| StrongsNumber::parse(s)).collect();
        let several = parsed.len() > 1;
        let mut partial = false;
        let mut keep = Vec::new();
        for n in parsed {
            match n {
                // `H0` marks a word that goes with its next occurrence.
                None => partial = true,
                Some(n) if several && is_dropped_beside_others(n) => {}
                Some(n) if is_object_marker(n) => partial = true,
                Some(n) => keep.push(key_of(n)),
            }
        }
        for key in keep {
            self.by_place
                .entry((key, ordinal))
                .or_default()
                .push_back(Found {
                    text: text.to_owned(),
                    before: before.to_owned(),
                    partial,
                });
        }
    }

    /// The next unused word with the number in one of `verses`.
    fn take(&mut self, key: Key, verses: &[u32]) -> Option<String> {
        for &verse in verses {
            let Some(list) = self.by_place.get_mut(&(key, verse)) else {
                continue;
            };
            let Some(mut word) = list.pop_front() else {
                continue;
            };
            let mut out = String::new();
            while word.partial {
                out.push_str(&word.before);
                out.push_str(&word.text);
                match list.pop_front() {
                    Some(next) => {
                        out.push_str(", ");
                        word = next;
                    }
                    None => return Some(spaced_once(&out)),
                }
            }
            out.push_str(&word.before);
            out.push_str(&word.text);
            return Some(spaced_once(&out));
        }
        None
    }
}

/// Untagged text and the word after it each bring their own spaces.
fn spaced_once(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_dropped_beside_others(n: StrongsNumber) -> bool {
    n.language == StrongsLanguage::Hebrew && (n.number == 413 || (9000..10_000).contains(&n.number))
}

fn is_object_marker(n: StrongsNumber) -> bool {
    n.language == StrongsLanguage::Hebrew && OBJECT_MARKERS.contains(&n.number)
}

/// Marks that come from an element around the text, not from a quotation.
fn is_element(mark: Mark) -> bool {
    matches!(
        mark,
        Mark::Added | Mark::Italic | Mark::Bold | Mark::SmallCaps | Mark::DivineName
    )
}

/// Whether a word's text stands in an element inside the verse, such as the translators' words.
fn is_inside_element(children: &[Inline]) -> bool {
    !children.is_empty()
        && children.iter().all(
            |c| matches!(c, Inline::Text { marks, .. } if marks.iter().any(|m| is_element(*m))),
        )
}

fn is_punctuation(c: char) -> bool {
    !c.is_alphanumeric() && !"([{“‘\"'".contains(c)
}

static LINE_END: Inline = Inline::Break;

/// Which variant readings of a text to read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Readings {
    /// The first of each set, which makes the line.
    First,
    /// Every one, as STEP's matching counts them.
    All,
}

/// The text nodes and words of a verse, in order. Notes and verse numbers are not part of the
/// line.
fn flatten(blocks: &[Block], readings: Readings) -> Vec<&Inline> {
    fn walk<'a>(nodes: &'a [Inline], readings: Readings, out: &mut Vec<&'a Inline>) {
        // Readings of the same place stand beside each other, with at most space between.
        let mut after_reading = false;
        for node in nodes {
            match node {
                Inline::Variant { children, .. } => {
                    if readings == Readings::All || !after_reading {
                        walk(children, readings, out);
                    }
                    after_reading = true;
                }
                Inline::Text { text, .. } if text.trim().is_empty() => out.push(node),
                Inline::Reference { children, .. } => {
                    after_reading = false;
                    walk(children, readings, out);
                }
                Inline::Text { .. } | Inline::Word { .. } | Inline::Break => {
                    after_reading = false;
                    out.push(node);
                }
                Inline::Verse { .. } | Inline::Note { .. } | Inline::Removed { .. } => {}
            }
        }
    }
    let mut out = Vec::new();
    for block in blocks {
        match block {
            Block::Heading {
                canonical: false, ..
            } => {}
            Block::Heading { children, .. } | Block::Paragraph { children } => {
                walk(children, readings, &mut out);
            }
            Block::Lines { lines } => {
                for line in lines {
                    walk(&line.children, readings, &mut out);
                    // The next line's first word is not part of this one's last.
                    out.push(&LINE_END);
                }
            }
        }
    }
    out
}

fn plain(nodes: &[Inline]) -> String {
    nodes
        .iter()
        .map(|n| match n {
            Inline::Text { text, .. } => text.clone(),
            Inline::Word { children, .. } | Inline::Reference { children, .. } => plain(children),
            Inline::Break => " ".to_owned(),
            _ => String::new(),
        })
        .collect()
}

fn column(top: Inline, panes: usize) -> InterlinearColumn {
    InterlinearColumn {
        top: vec![top],
        under: vec![String::new(); panes],
        original: None,
        transliteration: None,
        grammar: Vec::new(),
    }
}

/// The columns of a verse of the first version. Punctuation joins the word before it.
fn columns_of(blocks: &[Block], others: usize) -> Vec<InterlinearColumn> {
    let mut out: Vec<InterlinearColumn> = Vec::new();
    for inline in flatten(blocks, Readings::First) {
        match inline {
            // A word with no text has no column and takes no match, as in STEP's page. In the
            // other versions it still counts.
            Inline::Word { children, .. } if plain(children).trim().is_empty() => {}
            Inline::Word { morph, .. } => {
                let mut c = column(inline.clone(), others);
                c.grammar.clone_from(morph);
                out.push(c);
            }
            Inline::Text { text, marks } => {
                let mut rest = text.as_str();
                if let Some(previous) = out.last_mut() {
                    // Up to the first space after the punctuation that closes the word.
                    let end = rest
                        .find(|c: char| c.is_whitespace() || !is_punctuation(c))
                        .unwrap_or(rest.len());
                    let (closing, after) = rest.split_at_checked(end).unwrap_or(("", rest));
                    if !closing.is_empty() {
                        previous.top.push(Inline::Text {
                            text: closing.to_owned(),
                            marks: marks.clone(),
                        });
                    }
                    rest = after;
                }
                if !rest.trim().is_empty() {
                    out.push(column(
                        Inline::Text {
                            text: rest.trim().to_owned(),
                            marks: marks.clone(),
                        },
                        others,
                    ));
                }
            }
            _ => {}
        }
    }
    out
}

fn headings_of(blocks: &[Block]) -> Vec<Block> {
    blocks
        .iter()
        .filter(|b| {
            matches!(
                b,
                Block::Heading {
                    canonical: false,
                    ..
                }
            )
        })
        .cloned()
        .collect()
}

fn verse_blocks(h: &Handle, verse: u32, ordinal: u32) -> Result<Vec<Block>> {
    let mut doc = h
        .module
        .read_ordinal_doc(ordinal)
        .map_err(|e| read_err(h.id(), e))?;
    keep_empty_words(&mut doc.nodes);
    Ok(view::build(&[(verse, doc)]).blocks)
}

/// Give a word with no text an empty one, so that the view keeps it. A translation tags an
/// original word it does not render this way, and STEP's matching counts it.
fn keep_empty_words(nodes: &mut [Node]) {
    for node in nodes {
        match node {
            Node::Word(w) if w.children.is_empty() => {
                w.children.push(Node::Text {
                    text: String::new(),
                });
            }
            Node::Word(w) => keep_empty_words(&mut w.children),
            Node::Verse(n) => keep_empty_words(&mut n.children),
            Node::Division(n) => keep_empty_words(&mut n.children),
            Node::Paragraph(n) | Node::LineGroup(n) => keep_empty_words(&mut n.children),
            Node::Line(n) => keep_empty_words(&mut n.children),
            Node::Heading(n) => keep_empty_words(&mut n.children),
            Node::Quote(n) => keep_empty_words(&mut n.children),
            Node::Emphasis(n) => keep_empty_words(&mut n.children),
            Node::Transchange(n) => keep_empty_words(&mut n.children),
            Node::DivineName(n)
            | Node::Table(n)
            | Node::Row(n)
            | Node::Cell(n)
            | Node::List(n)
            | Node::Item(n) => keep_empty_words(&mut n.children),
            Node::Unknown(n) => keep_empty_words(&mut n.children),
            Node::Variant(n) => keep_empty_words(&mut n.children),
            Node::Reference(n) => keep_empty_words(&mut n.children),
            _ => {}
        }
    }
}

/// The numbers of a tagged word of the first version.
fn numbers_of(top: &[Inline]) -> Vec<StrongsNumber> {
    match top.first() {
        Some(Inline::Word { strongs, .. }) => strongs
            .iter()
            .filter_map(|s| StrongsNumber::parse(s))
            .collect(),
        _ => Vec::new(),
    }
}

/// Place another version's words under the columns of one verse.
fn place(
    columns: &mut [InterlinearColumn],
    pane: usize,
    words: &mut Words,
    verses: &[u32],
    fill: bool,
) {
    for c in columns {
        let mut found: Vec<String> = Vec::new();
        for number in numbers_of(&c.top) {
            let text = words
                .take(key_of(number), verses)
                .or_else(|| fill.then(|| fill_in(number).map(str::to_owned)).flatten());
            if let Some(text) = text {
                if !text.is_empty() && !found.contains(&text) {
                    found.push(text);
                }
            }
        }
        if let Some(under) = c.under.get_mut(pane) {
            *under = found.join(" ");
        }
    }
}

/// One verse of the first version: its number, ordinal and blocks.
struct BaseVerse {
    number: u32,
    blocks: Vec<Block>,
}

fn has_numbers(blocks: &[Block]) -> bool {
    flatten(blocks, Readings::All)
        .iter()
        .any(|i| matches!(i, Inline::Word { strongs, .. } if !strongs.is_empty()))
}

/// What one other version brings: its words and where each base verse looks for them.
struct Other {
    words: Words,
    targets: Vec<Vec<u32>>,
    word_data: bool,
    /// The version has no text for any of the verses.
    empty: bool,
    numbers_suspect: bool,
}

/// A Hebrew psalm title is a verse of its own, which maps to verse 0 of a translation, while
/// the translation's text for the title comes with its verse 1. Where a numbered verse of the
/// first version maps to a verse 0, the title is read from verse 1 and counted there.
fn move_titles(
    h: &Handle,
    verses: &[BaseVerse],
    targets: &[Vec<u32>],
    read: &mut HashMap<u32, Vec<Block>>,
) -> Result<()> {
    let vt = h.v11n();
    let titles: BTreeSet<u32> = verses
        .iter()
        .zip(targets)
        .filter(|(v, _)| v.number > 0)
        .flat_map(|(_, t)| t)
        .copied()
        .filter(|&o| vt.decode_ordinal(o).2 == 0)
        .collect();
    for zero in titles {
        let (b, c, _) = vt.decode_ordinal(zero);
        let one = vt.ordinal(b, c, 1);
        let first = match read.remove(&one) {
            Some(blocks) => blocks,
            None => verse_blocks(h, 1, one)?,
        };
        let (title, rest): (Vec<Block>, Vec<Block>) = first.into_iter().partition(|b| {
            matches!(
                b,
                Block::Heading {
                    canonical: true,
                    ..
                }
            )
        });
        read.entry(zero).or_default().extend(title);
        read.insert(one, rest);
    }
    Ok(())
}

fn read_other(
    base: &Handle,
    h: &Handle,
    book: &str,
    chapter: u32,
    verses: &[BaseVerse],
) -> Result<Other> {
    let (vb, vt) = (base.v11n(), h.v11n());
    let same_language = base.language().split('-').next() == h.language().split('-').next();
    let targets: Vec<Vec<u32>> = verses
        .iter()
        .map(|v| {
            VerseKey::new(vb, book, chapter, v.number)
                .and_then(|key| map_verse(&key, vt))
                .map(|p| p.verses().map(|k| k.ordinal()).collect())
                .unwrap_or_default()
        })
        .collect();

    let mut read: HashMap<u32, Vec<Block>> = HashMap::new();
    for &o in targets.iter().flatten() {
        if let Entry::Vacant(free) = read.entry(o) {
            free.insert(verse_blocks(h, vt.decode_ordinal(o).2, o)?);
        }
    }
    move_titles(h, verses, &targets, &mut read)?;

    let mut words = Words::default();
    let mut word_data = false;
    for (&o, blocks) in &read {
        word_data |= has_numbers(blocks);
        words.add_verse(o, blocks);
    }

    let mut agreement = Agreement::default();
    if same_language && word_data {
        for (verse, t) in verses.iter().zip(&targets) {
            let other = t.iter().filter_map(|o| read.get(o)).flatten();
            // Only the numbers are counted, which no language's small words change.
            Difference::new(compare::read(&verse.blocks), compare::read(other), false)
                .count(&mut agreement);
        }
    }
    Ok(Other {
        words,
        targets,
        word_data,
        empty: read.values().all(Vec::is_empty),
        numbers_suspect: !agreement.trusted(),
    })
}

/// The lexicons chosen in the word panel: `step` or a lexicon module's id for each language.
#[derive(Debug, Clone, Deserialize)]
pub struct Lexicons {
    pub greek: String,
    pub hebrew: String,
}

impl Default for Lexicons {
    fn default() -> Lexicons {
        Lexicons {
            greek: STEP_LEXICON.to_owned(),
            hebrew: STEP_LEXICON.to_owned(),
        }
    }
}

impl Library {
    /// One chapter word by word. The first of `modules` gives the columns; `place` is in its
    /// numbering. Dictionary forms come from the chosen lexicons, as in the word panel, and a number
    /// without an entry has none.
    ///
    /// # Errors
    ///
    /// No version or too many, or the first version cannot be read at that place.
    pub fn interlinear(
        &self,
        modules: &[String],
        book: &str,
        chapter: u32,
        lexicons: &Lexicons,
    ) -> Result<InterlinearChapter> {
        let Some((first, others)) = modules
            .split_first()
            .filter(|_| modules.len() <= MAX_VERSIONS)
        else {
            return Err(Error::new(
                ErrorCode::Module,
                format!("Choose from one to {MAX_VERSIONS} versions."),
            ));
        };
        let base = self.handle(first)?;
        check_place(&base, book, chapter)?;
        let v11n = base.v11n();

        let mut verses = Vec::new();
        for number in 0..=v11n.last_verse(book, chapter) {
            let blocks = verse_blocks(&base, number, v11n.ordinal(book, chapter, number))?;
            if !blocks.is_empty() {
                verses.push(BaseVerse { number, blocks });
            }
        }

        let mut out: Vec<InterlinearVerse> = verses
            .iter()
            .map(|v| InterlinearVerse {
                label: if v.number == 0 {
                    String::new()
                } else {
                    v.number.to_string()
                },
                headings: headings_of(&v.blocks),
                columns: columns_of(&v.blocks, others.len()),
            })
            .collect();

        let mut panes = vec![InterlinearPane {
            pane: pane_of(&base, None, out.iter().all(|v| v.columns.is_empty())),
            word_data: verses.iter().any(|v| has_numbers(&v.blocks)),
            numbers_suspect: false,
        }];
        for (i, id) in others.iter().enumerate() {
            let outcome = self.handle(id).and_then(|h| {
                if !h.v11n().contains_book(book) {
                    return Err(crate::reading::no_such_book(&h, book));
                }
                read_other(&base, &h, book, chapter, &verses).map(|o| (h, o))
            });
            match outcome {
                Ok((h, mut other)) => {
                    let fill = !is_original(&h.language());
                    for (verse, targets) in out.iter_mut().zip(&other.targets) {
                        place(&mut verse.columns, i, &mut other.words, targets, fill);
                    }
                    panes.push(InterlinearPane {
                        pane: pane_of(&h, None, other.empty),
                        word_data: other.word_data,
                        numbers_suspect: other.numbers_suspect,
                    });
                }
                Err(e) => {
                    let h = self.handle(id).ok();
                    let pane = h.as_deref().map_or_else(
                        || ParallelPane {
                            module: id.clone(),
                            description: id.clone(),
                            direction: crate::Direction::Ltr,
                            language: "en".to_owned(),
                            problem: Some(e.message.clone()),
                            empty: false,
                        },
                        |h| pane_of(h, Some(e.message.clone()), false),
                    );
                    panes.push(InterlinearPane {
                        pane,
                        word_data: false,
                        numbers_suspect: false,
                    });
                }
            }
        }

        self.add_dictionary_forms(&mut out, lexicons);
        let (previous, next) = Self::neighbours(&base, book, chapter)?;
        Ok(InterlinearChapter {
            book: book.to_owned(),
            book_name: name_of(book),
            chapter,
            title: format!("{} {chapter}", name_of(book)),
            previous,
            next,
            panes,
            verses: out,
        })
    }

    /// The dictionary form and transliteration of each tagged word, each number looked up once.
    fn add_dictionary_forms(&self, verses: &mut [InterlinearVerse], lexicons: &Lexicons) {
        let mut seen: HashMap<Key, (Option<String>, Option<String>)> = HashMap::new();
        for column in verses.iter_mut().flat_map(|v| &mut v.columns) {
            let mut forms = Vec::new();
            let mut sounds = Vec::new();
            for number in numbers_of(&column.top) {
                let (form, sound) = seen.entry(key_of(number)).or_insert_with(|| {
                    let source = match number.language {
                        StrongsLanguage::Greek => &lexicons.greek,
                        StrongsLanguage::Hebrew => &lexicons.hebrew,
                    };
                    self.get_lexicon_entry(&number.to_string(), Some(source))
                        .map(|e| (e.headword, e.transliteration))
                        .unwrap_or_default()
                });
                forms.extend(form.clone());
                sounds.extend(sound.clone());
            }
            column.original = (!forms.is_empty()).then(|| forms.join(" "));
            column.transliteration = (!sounds.is_empty()).then(|| sounds.join(" "));
        }
    }
}

fn pane_of(h: &Handle, problem: Option<String>, empty: bool) -> ParallelPane {
    ParallelPane {
        module: h.id().to_owned(),
        description: h.description.clone(),
        direction: h.direction(),
        language: h.language(),
        problem,
        empty,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blocks(osis: &str) -> Vec<Block> {
        let mut doc = jsword_rs::osis::parse(osis);
        keep_empty_words(&mut doc.nodes);
        view::build(&[(1, doc)]).blocks
    }

    fn w(numbers: &str, text: &str) -> String {
        let lemma: Vec<String> = numbers.split(' ').map(|n| format!("strong:{n}")).collect();
        format!("<w lemma=\"{}\">{text}</w>", lemma.join(" "))
    }

    /// Each column's own text and what stands under it.
    fn matched(first: &str, other: &str, fill: bool) -> Vec<(String, String)> {
        let mut columns = columns_of(&blocks(first), 1);
        let mut words = Words::default();
        words.add_verse(7, &blocks(other));
        place(&mut columns, 0, &mut words, &[7], fill);
        columns
            .into_iter()
            .map(|c| (plain(&c.top), c.under.join("")))
            .collect()
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect()
    }

    #[test]
    fn a_repeated_number_takes_the_words_in_turn() {
        let first = format!("{} {}", w("G1", "one"), w("G1", "two"));
        let other = format!("{} {}", w("G1", "uno"), w("G1", "dos"));
        assert_eq!(
            matched(&first, &other, true),
            pairs(&[("one", "uno"), ("two", "dos")])
        );
    }

    #[test]
    fn untagged_text_stays_and_punctuation_joins_the_word_before() {
        let first = format!("And {}, then {}.", w("G1", "he"), w("G2", "went"));
        let got = matched(&first, "", true);
        assert_eq!(
            got,
            pairs(&[("And", ""), ("he,", ""), ("then", ""), ("went.", "")])
        );
    }

    #[test]
    fn untagged_words_before_a_match_come_with_it_without_its_punctuation() {
        let first = w("G2", "world");
        let other = format!("{}, the {}", w("G1", "so"), w("G2", "earth"));
        assert_eq!(
            matched(&first, &other, true),
            pairs(&[("world", "the earth")])
        );
    }

    #[test]
    fn hebrew_object_markers_and_common_words_are_filled_in_a_translation_only() {
        let first = format!("{} {}", w("H853", "x"), w("H1961", "was"));
        let other = w("H853", "ignored");
        assert_eq!(
            matched(&first, &other, true),
            pairs(&[("x", "[the]"), ("was", "[to be]")])
        );
        // Between two texts in the original languages nothing is filled in.
        assert_eq!(
            matched(&first, &other, false),
            pairs(&[("x", ""), ("was", "")])
        );
    }

    #[test]
    fn prefixes_beside_a_word_are_left_out_and_split_words_are_joined() {
        let first = w("H1254", "made");
        let other = format!("{} and {}", w("H1254 H9001", "did"), w("H1254", "make"));
        assert_eq!(matched(&first, &other, true), pairs(&[("made", "did")]));
        let split = format!("{} {}", w("H0 H1254", "did"), w("H1254", "make"));
        assert_eq!(
            matched(&first, &split, true),
            pairs(&[("made", "did, make")])
        );
    }

    #[test]
    fn several_numbers_give_several_words_once_each() {
        let first = w("G1 G2", "both");
        let other = format!("{} {}", w("G2", "b"), w("G1", "a"));
        assert_eq!(matched(&first, &other, true), pairs(&[("both", "a b")]));
    }

    #[test]
    fn an_untranslated_word_does_not_shift_the_words_after_it() {
        let first = format!("{} {}", w("G3588", "ho"), w("G3588", "ten"));
        let other = format!(
            "<w lemma=\"strong:G3588\"/> meek {}",
            w("G3588", "the earth")
        );
        assert_eq!(
            matched(&first, &other, true),
            pairs(&[("ho", ""), ("ten", "meek the earth")])
        );
    }

    #[test]
    fn a_blank_word_of_the_first_version_takes_no_match() {
        let first = format!("<w lemma=\"strong:G1\"/> {}", w("G1", "town"));
        assert_eq!(
            matched(&first, &w("G1", "ville"), true),
            pairs(&[("town", "ville")])
        );
    }

    #[test]
    fn words_from_two_lines_of_poetry_are_not_glued() {
        let first = w("G2", "resolved");
        let other = format!(
            "<l level=\"1\">{} evil;</l><l level=\"2\">{}</l>",
            w("G1", "no"),
            w("G2", "I have resolved")
        );
        assert_eq!(
            matched(&first, &other, true),
            pairs(&[("resolved", "evil; I have resolved")])
        );
    }

    #[test]
    fn variant_readings_count_for_matching_and_the_first_makes_the_line() {
        let readings = format!(
            "<seg type=\"x-variant\" subType=\"x-1\">{}</seg> <seg type=\"x-variant\" subType=\"x-2\">{}</seg>",
            w("G1", "one"),
            w("G1", "other")
        );
        let line: Vec<String> = columns_of(&blocks(&readings), 0)
            .iter()
            .map(|c| plain(&c.top))
            .collect();
        assert_eq!(line, ["one"]);
        let first = format!("{} {}", w("G1", "a"), w("G1", "b"));
        assert_eq!(
            matched(&first, &readings, true),
            pairs(&[("a", "one"), ("b", "other")])
        );
    }

    #[test]
    fn a_word_the_translators_added_takes_no_text_from_before_it() {
        let first = format!("{} {}", w("G1", "hear"), w("G2", "speech"));
        let other = format!(
            "unto me, <transChange type=\"added\">{}</transChange> {}",
            w("G1", "and hear"),
            w("G2", "my speech")
        );
        assert_eq!(
            matched(&first, &other, true),
            pairs(&[("hear", "and hear"), ("speech", "unto me, my speech")])
        );
    }
}
