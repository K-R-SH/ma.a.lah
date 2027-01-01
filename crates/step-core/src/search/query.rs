//! The queries: words, a phrase or Strong's numbers, in a part of the Bible, a page at a time.
//! Results are in Bible order unless relevance is asked for.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use jsword_rs::passage::Passage;
use jsword_rs::versification::{Testament, Versification};
use tantivy::collector::{DocSetCollector, TopDocs};
use tantivy::query::{
    BooleanQuery, Occur, PhraseQuery, Query, RegexPhraseQuery, RegexQuery, TermQuery,
};
use tantivy::schema::{Field, IndexRecordOption};
use tantivy::{DocAddress, Index, Searcher, Term};

use super::index::{self, failed, Fields, Meta};
use super::merge::{self, Found, Row};
use super::stem::Stemming;
use super::syntax::{self, Clause, Item};
use super::text::{verse_text, VerseText};
use super::tokens::{tokens, Word};
use super::{
    BuildingBible, CountScope, Hit, HitText, Marked, Match, Progress, Scope, Search, SearchMode,
    SearchQuery, SearchResults, SearchState, SkippedBible, SortOrder, StrongsCount, StrongsMatch,
};
use crate::count::count;
use crate::error::{Error, ErrorCode, Result};
use crate::library::Library;
use crate::reading::{read_err, Handle, Place};
use crate::study::StrongsNumber;

/// A shown verse is cut when it is longer than this, keeping the first match in sight.
const LONGEST: usize = 240;
/// How much text before the first match a cut verse keeps.
const LEAD: usize = 80;
/// How many of the first verses found the matches by Strong's number are counted in.
const MATCH_BASIS: usize = 100;

/// The query for what a verse must have, and the one for what it must not.
type Queries = (Box<dyn Query>, Option<Box<dyn Query>>);

/// What is looked for, read from the query's text.
pub(super) enum Sought {
    Words(Vec<Clause>),
    Phrase(Vec<String>),
    Strongs(Vec<StrongsNumber>, Match),
}

impl Sought {
    /// `None` when there is nothing to look for.
    fn read(
        mode: SearchMode,
        matching: Match,
        text: &str,
        stemming: Option<&Stemming>,
    ) -> Result<Option<Sought>> {
        let words = || {
            tokens(text)
                .into_iter()
                .map(|w| w.folded)
                .collect::<Vec<_>>()
        };
        let sought = match mode {
            SearchMode::Words => Sought::Words(syntax::parse(text, stemming)?),
            SearchMode::Phrase => Sought::Phrase(words()),
            SearchMode::Strongs => Sought::Strongs(
                text.split_whitespace()
                    .map(|item| {
                        StrongsNumber::parse(item).ok_or_else(|| {
                            Error::new(
                                ErrorCode::BadStrongsNumber,
                                format!(
                                    "Write G (Greek) or H (Hebrew) before the number, as in G509. \"{item}\" is not a Strong's number."
                                ),
                            )
                        })
                    })
                    .collect::<Result<_>>()?,
                matching,
            ),
        };
        let empty = match &sought {
            Sought::Words(c) => c.is_empty(),
            Sought::Phrase(w) => w.is_empty(),
            Sought::Strongs(n, _) => n.is_empty(),
        };
        Ok((!empty).then_some(sought))
    }

    /// What a verse must have, and what it must not have. The two are searched apart: with
    /// Tantivy's `MustNot`, an excluded phrase breaks an assertion inside Tantivy 0.27.
    pub(super) fn queries(&self, f: Fields) -> Result<Queries> {
        let term = |field: Field, text: &str| -> Box<dyn Query> {
            Box::new(TermQuery::new(
                Term::from_field_text(field, text),
                IndexRecordOption::WithFreqs,
            ))
        };
        let all = |queries: Vec<Box<dyn Query>>| -> Box<dyn Query> {
            Box::new(BooleanQuery::new(
                queries.into_iter().map(|q| (Occur::Must, q)).collect(),
            ))
        };
        let either = |mut queries: Vec<Box<dyn Query>>| -> Box<dyn Query> {
            if queries.len() == 1 {
                return queries.remove(0);
            }
            Box::new(BooleanQuery::new(
                queries.into_iter().map(|q| (Occur::Should, q)).collect(),
            ))
        };
        let phrase = |w: &[String]| -> Box<dyn Query> {
            match w {
                [one] => term(f.text, one),
                _ => Box::new(PhraseQuery::new(
                    w.iter().map(|w| Term::from_field_text(f.text, w)).collect(),
                )),
            }
        };
        let item = |item: &Item| -> Result<Box<dyn Query>> {
            Ok(match item {
                Item::Word(w) => term(f.text, w),
                // The word as typed as well: a stemmer can take it apart differently once its
                // accents are left off, as in French `lumière` and `lumiere`.
                Item::Form(word, stem) => either(vec![term(f.text, word), term(f.stem, stem)]),
                Item::Wild(parts) => Box::new(compiled(&pattern(parts), f.text)?),
                Item::Phrase(held) => {
                    let words: Vec<String> = held
                        .iter()
                        .filter_map(|i| match i {
                            Item::Word(w) => Some(w.clone()),
                            _ => None,
                        })
                        .collect();
                    if words.len() == held.len() {
                        phrase(&words)
                    } else {
                        let patterns = held
                            .iter()
                            .map(|i| match i {
                                Item::Wild(parts) => pattern(parts),
                                Item::Word(w) => literal(w),
                                // Held words are exact, and a run is never held inside another.
                                Item::Form(..) | Item::Phrase(_) => String::new(),
                            })
                            .collect::<Vec<_>>();
                        // Tantivy compiles these only while searching, too late to say why.
                        for p in &patterns {
                            compiled(p, f.text)?;
                        }
                        let mut query = RegexPhraseQuery::new(f.text, patterns);
                        // However many words fit: running over would read as a damaged index.
                        query.set_max_expansions(u32::MAX);
                        Box::new(query)
                    }
                }
            })
        };
        let items = |c: &Clause| c.any.iter().map(&item).collect::<Result<Vec<_>>>();
        Ok(match self {
            Sought::Words(clauses) => {
                let (mut needed, mut left_out) = (Vec::new(), Vec::new());
                for c in clauses {
                    if c.excluded {
                        left_out.extend(items(c)?);
                    } else {
                        needed.push(either(items(c)?));
                    }
                }
                let left_out = (!left_out.is_empty()).then(|| either(left_out));
                (all(needed), left_out)
            }
            Sought::Phrase(w) => (phrase(w), None),
            Sought::Strongs(n, matching) => {
                let numbers = n.iter().map(|n| term(f.strongs, &n.to_string())).collect();
                let query = match matching {
                    Match::All => all(numbers),
                    Match::Any => either(numbers),
                };
                (query, None)
            }
        })
    }

    /// The stretches of a verse that matched.
    fn marks(&self, verse: &VerseText, stemming: Option<&Stemming>) -> Vec<Range<usize>> {
        let words = tokens(&verse.text);
        let range = |w: &Word| w.start..w.end;
        let runs = |sought: &[String]| -> Vec<Range<usize>> {
            words
                .windows(sought.len())
                .filter(|run| run.iter().map(|w| &w.folded).eq(sought.iter()))
                .filter_map(|run| Some(run.first()?.start..run.last()?.end))
                .collect()
        };
        let held = |sought: &[Item]| -> Vec<Range<usize>> {
            words
                .windows(sought.len())
                .filter(|run| {
                    run.iter()
                        .zip(sought)
                        .all(|(w, item)| is(item, &w.folded, || None))
                })
                .filter_map(|run| Some(run.first()?.start..run.last()?.end))
                .collect()
        };
        match self {
            Sought::Words(clauses) => {
                let mut found: Vec<Range<usize>> = clauses
                    .iter()
                    .filter(|c| !c.excluded)
                    .flat_map(|c| &c.any)
                    .flat_map(|item| match item {
                        Item::Phrase(sought) => held(sought),
                        one => words
                            .iter()
                            .filter(|w| {
                                let stem = || Some(stemming?.stem(verse.text.get(w.start..w.end)?));
                                is(one, &w.folded, stem)
                            })
                            .map(range)
                            .collect(),
                    })
                    .collect();
                found.sort_by_key(|r| r.start);
                found.into_iter().fold(Vec::new(), join)
            }
            Sought::Phrase(sought) => runs(sought).into_iter().fold(Vec::new(), join),
            Sought::Strongs(sought, _) => verse
                .tagged
                .iter()
                .filter(|(_, numbers)| {
                    numbers
                        .iter()
                        .any(|n| sought.iter().any(|s| carries(*n, *s)))
                })
                .map(|(r, _)| r.clone())
                .collect(),
        }
    }
}

/// The query for a pattern. One that does not compile is the fault of what was typed, not of the
/// index: many `*` or a very long word beside one can make it too large.
fn compiled(pattern: &str, field: Field) -> Result<RegexQuery> {
    RegexQuery::from_pattern(pattern, field).map_err(|_too_large| {
        Error::new(
            ErrorCode::BadQuery,
            "That * search is too large. Use fewer * or shorter words.",
        )
    })
}

/// Whether a folded word is the one an item of one word asks for.
fn is(item: &Item, word: &str, stem: impl Fn() -> Option<String>) -> bool {
    match item {
        Item::Form(typed, sought) => typed == word || stem().is_some_and(|s| s == *sought),
        Item::Word(sought) => sought == word,
        Item::Wild(parts) => syntax::fits(parts, word),
        Item::Phrase(_) => false,
    }
}

/// A word as a pattern that matches only itself.
fn literal(word: &str) -> String {
    let mut out = String::new();
    for c in word.chars() {
        if r"\.+*?()|[]{}^$".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The pattern of a `*` word.
fn pattern(parts: &[String]) -> String {
    parts
        .iter()
        .map(|p| literal(p))
        .collect::<Vec<_>>()
        .join(".*")
}

/// Whether a word tagged `tag` carries the number looked for: without a letter, any extension of
/// the number counts.
fn carries(tag: StrongsNumber, sought: StrongsNumber) -> bool {
    if sought.suffix.is_some() {
        tag == sought
    } else {
        tag.entry() == sought
    }
}

/// Add a range, joining it to the one before when they overlap (a phrase that repeats a word).
fn join(mut ranges: Vec<Range<usize>>, next: Range<usize>) -> Vec<Range<usize>> {
    match ranges.last_mut() {
        Some(last) if next.start <= last.end => last.end = last.end.max(next.end),
        _ => ranges.push(next),
    }
    ranges
}

/// The verse as pieces, marked where it matched, and cut around the first match when it is long.
fn pieces(verse: &VerseText, marks: &[Range<usize>]) -> Vec<Marked> {
    let text = verse.text.as_str();
    let (from, to) = window(text, marks.first().map_or(0, |m| m.start));
    let mut out = Vec::new();
    let mut at = from;
    let mut push = |range: Range<usize>, marked: bool| {
        if !range.is_empty() {
            out.push(Marked {
                text: text.get(range).unwrap_or_default().to_owned(),
                marked,
            });
        }
    };
    for m in marks {
        let (start, end) = (m.start.clamp(at, to), m.end.clamp(at, to));
        if start < end {
            push(at..start, false);
            push(start..end, true);
            at = end;
        }
    }
    push(at..to, false);
    if from > 0 {
        out.insert(0, ellipsis());
    }
    if to < text.len() {
        out.push(ellipsis());
    }
    out
}

fn ellipsis() -> Marked {
    Marked {
        text: "…".to_owned(),
        marked: false,
    }
}

/// The part of the text to show: all of it, or about [`LONGEST`] bytes that hold `first`, cut
/// between words.
fn window(text: &str, first: usize) -> (usize, usize) {
    if text.chars().count() <= LONGEST {
        return (0, text.len());
    }
    let back = |from: usize, chars: usize| {
        text.get(..from)
            .unwrap_or_default()
            .char_indices()
            .rev()
            .nth(chars.saturating_sub(1))
            .map_or(0, |(i, _)| i)
    };
    let ahead = |from: usize, chars: usize| {
        text.get(from..)
            .unwrap_or_default()
            .char_indices()
            .nth(chars)
            .map_or(text.len(), |(i, _)| from + i)
    };
    let mut start = back(first, LEAD);
    if start > 0 {
        start = text
            .get(start..first)
            .and_then(|lead| {
                lead.char_indices()
                    .find(|(_, c)| c.is_whitespace())
                    .map(|(i, c)| start + i + c.len_utf8())
            })
            .unwrap_or(first);
    }
    let mut end = ahead(start, LONGEST);
    if end < text.len() {
        end = text
            .get(first..end)
            .and_then(|tail| tail.rfind(char::is_whitespace))
            .map_or(end, |i| first + i);
    }
    (start, end.max(start))
}

/// The verse ordinal of each of `found`.
fn ordinals(searcher: &Searcher, found: impl IntoIterator<Item = DocAddress>) -> Result<Vec<u32>> {
    let mut columns = HashMap::new();
    let mut out = Vec::new();
    for address in found {
        let column = match columns.entry(address.segment_ord) {
            std::collections::hash_map::Entry::Occupied(c) => c.into_mut(),
            std::collections::hash_map::Entry::Vacant(v) => v.insert(
                searcher
                    .segment_reader(address.segment_ord)
                    .fast_fields()
                    .u64("ord")
                    .map_err(failed)?,
            ),
        };
        if let Some(ordinal) = column.first(address.doc_id) {
            out.push(u32::try_from(ordinal).map_err(failed)?);
        }
    }
    Ok(out)
}

/// Every verse ordinal that matches, in order.
pub(super) fn matching(index: &Index, query: &dyn Query) -> Result<Vec<u32>> {
    let searcher = index.reader().map_err(failed)?.searcher();
    let found = searcher.search(query, &DocSetCollector).map_err(failed)?;
    let mut out = ordinals(&searcher, found)?;
    out.sort_unstable();
    Ok(out)
}

/// Every verse ordinal that matches, the best match first, ties in order.
pub(super) fn ranked(index: &Index, query: &dyn Query) -> Result<Vec<u32>> {
    let searcher = index.reader().map_err(failed)?.searcher();
    let all = usize::try_from(searcher.num_docs()).map_err(failed)?.max(1);
    let found = searcher
        .search(query, &TopDocs::with_limit(all).order_by_score())
        .map_err(failed)?;
    let (weights, addresses): (Vec<_>, Vec<_>) = found.into_iter().unzip();
    let mut scored: Vec<_> = weights
        .into_iter()
        .zip(ordinals(&searcher, addresses)?)
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    Ok(scored.into_iter().map(|(_, ordinal)| ordinal).collect())
}

/// The verse ordinals a scope allows, as inclusive ranges, or why the Bible has none there.
pub(super) enum Allowed {
    All,
    Within(Vec<(u32, u32)>),
    Nothing(String),
}

impl Allowed {
    pub(super) fn holds(&self, ordinal: u32) -> bool {
        match self {
            Allowed::All => true,
            Allowed::Within(r) => r.iter().any(|&(a, b)| (a..=b).contains(&ordinal)),
            Allowed::Nothing(_) => false,
        }
    }
}

/// The names of the testaments the module has text in.
fn testaments(h: &Handle) -> Result<(bool, bool)> {
    let v11n = h.v11n();
    let entries = h.module.entry_ordinals().map_err(|e| read_err(h.id(), e))?;
    let has = |t: Testament| {
        entries
            .iter()
            .any(|&o| v11n.testament(o) == t && v11n.decode_ordinal(o).2 > 0)
    };
    Ok((has(Testament::Old), has(Testament::New)))
}

fn testament_range(v11n: &Versification, testament: Testament) -> (u32, u32) {
    match testament {
        Testament::Old => (0, v11n.max_ot_ordinal()),
        Testament::New => (v11n.max_ot_ordinal() + 1, v11n.max_ordinal()),
    }
}

pub(super) fn allowed(h: &Handle, scope: &Scope) -> Result<Allowed> {
    let v11n = h.v11n();
    let (testament, name) = match scope {
        Scope::All => return Ok(Allowed::All),
        Scope::OldTestament => (Testament::Old, "Old Testament"),
        Scope::NewTestament => (Testament::New, "New Testament"),
        Scope::Range { text } => return range(h, text.trim()),
    };
    let (old, new) = testaments(h)?;
    let has = match testament {
        Testament::Old => old,
        Testament::New => new,
    };
    Ok(if has {
        Allowed::Within(vec![testament_range(v11n, testament)])
    } else {
        Allowed::Nothing(format!("The Bible has no {name} text."))
    })
}

/// A typed book or passage range, in the module's own numbering.
fn range(h: &Handle, text: &str) -> Result<Allowed> {
    Ok(Allowed::Within(passage(h, text)?.ranges().to_vec()))
}

/// The passage the text names, if the Bible has text in it.
fn passage(h: &Handle, text: &str) -> Result<Passage> {
    let v11n = h.v11n();
    let wrong = |why: String| Error::new(ErrorCode::InvalidScope, why);
    let has = || -> Result<String> {
        let (old, new) = testaments(h)?;
        Ok(match (old, new) {
            (true, false) => "the Old Testament",
            (false, true) => "the New Testament",
            _ => "the Old and New Testaments",
        }
        .to_owned())
    };
    let parsed = Passage::parse(v11n, text).ok().filter(|p| !p.is_empty());
    let Some(passage) = parsed else {
        return Err(wrong(format!(
            "\"{text}\" is not a book or passage. {} has {}.",
            h.description,
            has()?
        )));
    };
    let entries = h.module.entry_ordinals().map_err(|e| read_err(h.id(), e))?;
    let within = Allowed::Within(passage.ranges().to_vec());
    if !entries
        .iter()
        .any(|&o| v11n.decode_ordinal(o).2 > 0 && within.holds(o))
    {
        return Err(wrong(format!(
            "{} has no text for \"{text}\". It has {}.",
            h.description,
            has()?
        )));
    }
    Ok(passage)
}

pub(super) fn place(v11n: &Versification, ordinal: u32) -> Place {
    let (book, chapter, verse) = v11n.decode_ordinal(ordinal);
    Place {
        book: book.to_owned(),
        chapter,
        verse: Some(verse),
        verse_end: None,
    }
}

/// What searching one Bible came to.
enum One<'a> {
    Searched(Box<Searched<'a>>),
    Building(Progress),
    /// The Bible lacks the testament.
    Nothing(String),
}

/// A Bible that was searched.
pub(super) struct Searched<'a> {
    module: &'a str,
    h: Arc<Handle>,
    has_strongs_data: bool,
    /// What was looked for, as this Bible reads it. `None` when there was nothing.
    sought: Option<Sought>,
    stemming: Option<Stemming>,
    /// The ordinals found, in order.
    found: Vec<u32>,
    /// The same, best first, when that order was asked for.
    best: Option<Vec<u32>>,
}

impl<'s> Searched<'s> {
    /// A Bible whose verses are shown as they are, with nothing marked.
    pub(super) fn unmarked(module: &'s str, h: Arc<Handle>, found: Vec<u32>) -> Searched<'s> {
        Searched {
            module,
            h,
            has_strongs_data: false,
            sought: None,
            stemming: None,
            found,
            best: None,
        }
    }

    fn nothing<'a>(h: Arc<Handle>, meta: &Meta) -> Searched<'a> {
        Searched {
            module: "",
            h,
            has_strongs_data: meta.words_with_strongs > 0,
            sought: None,
            stemming: None,
            found: Vec::new(),
            best: None,
        }
    }

    /// Mark in the verses what `sought` matches.
    pub(super) fn mark(&mut self, sought: Option<Sought>) {
        self.sought = sought;
    }

    pub(super) fn v11n(&self) -> &'static Versification {
        self.h.v11n()
    }

    pub(super) fn found(&self) -> &[u32] {
        &self.found
    }

    /// A verse's text, and the stretches of it that matched.
    fn read(&self, ordinal: u32) -> Result<(VerseText, Vec<Range<usize>>)> {
        let doc = self
            .h
            .module
            .read_ordinal_doc(ordinal)
            .map_err(|e| read_err(self.h.id(), e))?;
        let verse = verse_text(&doc);
        let marks = self
            .sought
            .as_ref()
            .map(|s| s.marks(&verse, self.stemming.as_ref()))
            .unwrap_or_default();
        Ok((verse, marks))
    }
}

/// The verses of one Bible as rows, in the order given.
pub(super) fn alone<'a>(ordinals: impl Iterator<Item = &'a u32>) -> Vec<Row> {
    ordinals
        .map(|&ordinal| Row {
            at: None,
            found: vec![Found { bible: 0, ordinal }],
        })
        .collect()
}

/// A number is in no verse of a Bible without Strong's data: such a Bible is named, not listed as
/// if it had no match. When none has the data, the answer says so for them all instead.
fn skip_without_numbers(
    mode: SearchMode,
    modules: &[&str],
    bibles: &mut Vec<Searched<'_>>,
    results: &mut SearchResults,
) {
    if mode != SearchMode::Strongs || modules.len() < 2 || !results.has_strongs_data {
        return;
    }
    bibles.retain(|b| {
        if !b.has_strongs_data {
            results.skipped.push(SkippedBible {
                module: b.module.to_owned(),
                reason: format!("{} has no Strong's data.", b.module),
            });
        }
        b.has_strongs_data
    });
}

/// The row of one verse, with the text of each Bible that matched there.
pub(super) fn hit(bibles: &[Searched<'_>], row: &Row) -> Result<Hit> {
    let mut texts = Vec::new();
    for found in &row.found {
        let Some(bible) = bibles.get(found.bible) else {
            continue;
        };
        let (verse, marks) = bible.read(found.ordinal)?;
        let own = place(bible.h.v11n(), found.ordinal);
        texts.push(HitText {
            module: bible.module.to_owned(),
            place: own,
            text: pieces(&verse, &marks),
        });
    }
    let key = match row.at {
        Some(at) => place(merge::joined(), at),
        None => texts
            .first()
            .map(|t| t.place.clone())
            .ok_or_else(|| failed("a row without a verse"))?,
    };
    Ok(Hit { key, texts })
}

/// For each row, the numbers on the words that matched in any of its Bibles, counted once.
fn carried_in(bibles: &[Searched<'_>], rows: &[Row]) -> Result<HashMap<StrongsNumber, u32>> {
    let mut carried = HashMap::new();
    for row in rows {
        let mut here = Vec::new();
        for found in &row.found {
            if let Some(bible) = bibles.get(found.bible) {
                let (verse, marks) = bible.read(found.ordinal)?;
                here.extend(numbers_at(&verse, &marks));
            }
        }
        here.sort_by_key(std::string::ToString::to_string);
        here.dedup();
        for n in here {
            *carried.entry(n).or_default() += 1;
        }
    }
    Ok(carried)
}

impl Search {
    /// How a typed scope reads (`mt 5-7` is `Matthew 5-7`), or why it cannot be searched.
    pub fn read_scope(&self, library: &Library, module: &str, text: &str) -> Result<String> {
        let h = library.handle(module)?;
        Ok(passage(&h, text.trim())?.name())
    }

    /// Search the chosen Bibles, each on its own index, and join what they have verse by verse.
    /// Never waits for a build: a Bible without an index is queued at the head and named in the
    /// answer. An index that cannot be read is built again.
    ///
    /// With one Bible what cannot be searched is an error, or a note on an empty answer; with
    /// several, that Bible is skipped with the reason, as long as another can be searched.
    pub fn search(
        &self,
        library: &Library,
        query: &SearchQuery,
        offset: u32,
        limit: u32,
    ) -> Result<SearchResults> {
        let mut modules: Vec<&str> = Vec::new();
        for m in &query.modules {
            if !modules.contains(&m.as_str()) {
                modules.push(m);
            }
        }
        // Read before an index is looked for, so that a bad query is refused at once.
        let asked_for_something =
            Sought::read(query.mode, query.matching, &query.text, None)?.is_some();
        let mut results = SearchResults::empty();
        let mut bibles = self.gather(library, query, &modules, &mut results)?;
        if !asked_for_something {
            return Ok(results);
        }
        skip_without_numbers(query.mode, &modules, &mut bibles, &mut results);

        // One Bible keeps its own order, or the best match first; several are joined by verse.
        let several = modules.len() > 1;
        let rows = if several {
            merge::rows(
                bibles
                    .iter()
                    .enumerate()
                    .map(|(i, b)| (i, b.h.v11n(), b.found.as_slice())),
            )
        } else {
            alone(
                bibles
                    .iter()
                    .flat_map(|b| b.best.as_ref().unwrap_or(&b.found)),
            )
        };
        results.total = count(rows.len());
        for row in rows.iter().skip(offset as usize).take(limit as usize) {
            results.hits.push(hit(&bibles, row)?);
        }
        // Counted over the same first verses on every page, so the matches do not change with it.
        if query.mode != SearchMode::Strongs {
            // Not the best first: the same verses whatever the order.
            let first = if several {
                rows.into_iter().take(MATCH_BASIS).collect()
            } else {
                alone(bibles.iter().flat_map(|b| b.found.iter().take(MATCH_BASIS)))
            };
            results.strongs_matches = top_matches(library, carried_in(&bibles, &first)?);
        }
        Ok(results)
    }

    /// The verses each chosen Bible has, with what is skipped or still being built told in
    /// `results`.
    fn gather<'a>(
        &self,
        library: &Library,
        query: &SearchQuery,
        modules: &[&'a str],
        results: &mut SearchResults,
    ) -> Result<Vec<Searched<'a>>> {
        let several = modules.len() > 1;
        let mut bibles = Vec::new();
        // Why nothing could be searched, when no Bible can be: an error, or a lacking testament.
        let mut refused: Option<Error> = None;
        let mut lacking: Option<String> = None;
        for &module in modules {
            let one = self.one(library, query, module);
            // Told of every chosen Bible: one with no part to search still has its numbers.
            results.has_strongs_data |= matches!(
                self.finished(module),
                Ok(Some((_, meta))) if meta.words_with_strongs > 0
            );
            match one {
                Ok(One::Searched(bible)) => bibles.push(Searched { module, ..*bible }),
                Ok(One::Building(progress)) => results.building.push(BuildingBible {
                    module: module.to_owned(),
                    progress,
                }),
                Ok(One::Nothing(why)) => {
                    if several {
                        results.skipped.push(SkippedBible {
                            module: module.to_owned(),
                            reason: why.clone(),
                        });
                    }
                    lacking.get_or_insert(why);
                }
                Err(e)
                    if several
                        && matches!(e.code, ErrorCode::InvalidScope | ErrorCode::IndexFailed) =>
                {
                    results.skipped.push(SkippedBible {
                        module: module.to_owned(),
                        reason: e.message.clone(),
                    });
                    refused.get_or_insert(e);
                }
                Err(e) => return Err(e),
            }
        }
        if bibles.is_empty() {
            if !results.building.is_empty() {
                results.state = SearchState::Building;
            } else if let Some(e) = refused {
                return Err(e);
            } else {
                results.scope_note = lacking;
            }
        }
        Ok(bibles)
    }

    /// One Bible's part of a search.
    fn one<'a>(&self, library: &Library, query: &SearchQuery, module: &str) -> Result<One<'a>> {
        let h = library.handle(module)?;
        let allowed = allowed(&h, &query.scope)?;
        let building = || {
            self.progress(module)
                .unwrap_or(Progress { done: 0, total: 0 })
        };
        let Some((dir, meta)) = self.finished(module)? else {
            // Not queued again: the end of that build would ask again, and so on without end.
            // `ensure_index` tries again when the person asks for it.
            if let Some(e) = self.failure(module) {
                return Err(e);
            }
            self.ensure_index(module, true)?;
            return Ok(One::Building(building()));
        };
        // Only a Bible whose index holds stems can match other forms.
        let stemming = meta
            .language
            .as_deref()
            .filter(|_| query.forms)
            .and_then(Stemming::for_language);
        if let Allowed::Nothing(why) = allowed {
            return Ok(One::Nothing(why));
        }
        let Some(sought) =
            Sought::read(query.mode, query.matching, &query.text, stemming.as_ref())?
        else {
            return Ok(One::Searched(Box::new(Searched::nothing(h, &meta))));
        };
        let by_relevance = query.modules.len() == 1
            && query.sort == SortOrder::Relevance
            && !matches!(sought, Sought::Strongs(..));
        let found = index::open(&dir).and_then(|(index, fields)| {
            let (asked, left_out) = sought.queries(fields)?;
            let mut found = matching(&index, asked.as_ref())?;
            let mut best = by_relevance
                .then(|| ranked(&index, asked.as_ref()))
                .transpose()?;
            if let Some(left_out) = left_out {
                let out: HashSet<u32> = matching(&index, left_out.as_ref())?.into_iter().collect();
                found.retain(|o| !out.contains(o));
                if let Some(best) = &mut best {
                    best.retain(|o| !out.contains(o));
                }
            }
            Ok((found, best))
        });
        let (mut found, mut best) = match found {
            Ok(f) => f,
            Err(e) if e.code == ErrorCode::BadQuery => return Err(e),
            Err(_) => {
                self.rebuild(module)?;
                return Ok(One::Building(building()));
            }
        };
        found.retain(|&o| allowed.holds(o));
        if let Some(best) = &mut best {
            best.retain(|&o| allowed.holds(o));
        }
        Ok(One::Searched(Box::new(Searched {
            sought: Some(sought),
            stemming,
            found,
            best,
            ..Searched::nothing(h, &meta)
        })))
    }

    /// How many verses of a Bible carry a number, and in which testament. Queues the index when
    /// there is none.
    pub fn count_strongs(
        &self,
        library: &Library,
        module: &str,
        number: &str,
    ) -> Result<StrongsCount> {
        let h = library.handle(module)?;
        let number = StrongsNumber::parse(number).ok_or_else(|| {
            Error::new(
                ErrorCode::BadStrongsNumber,
                format!("\"{number}\" is not a Strong's number."),
            )
        })?;
        let Some((dir, _)) = self.finished(module)? else {
            if let Some(e) = self.failure(module) {
                return Err(e);
            }
            self.ensure_index(module, true)?;
            return Ok(StrongsCount {
                state: SearchState::Building,
                count: 0,
                scope: CountScope::Both,
            });
        };
        let sought = Sought::Strongs(vec![number], Match::All);
        let found = index::open(&dir)
            .and_then(|(index, fields)| matching(&index, sought.queries(fields)?.0.as_ref()));
        let Ok(found) = found else {
            self.rebuild(module)?;
            return Ok(StrongsCount {
                state: SearchState::Building,
                count: 0,
                scope: CountScope::Both,
            });
        };
        let v11n = h.v11n();
        let old = found.iter().any(|&o| v11n.testament(o) == Testament::Old);
        let new = found.iter().any(|&o| v11n.testament(o) == Testament::New);
        Ok(StrongsCount {
            state: SearchState::Ready,
            count: u32::try_from(found.len()).unwrap_or(u32::MAX),
            scope: match (old, new) {
                (true, false) => CountScope::Ot,
                (false, true) => CountScope::Nt,
                _ => CountScope::Both,
            },
        })
    }
}

/// The numbers on the tagged words that a match touches.
fn numbers_at<'a>(
    verse: &'a VerseText,
    marks: &'a [Range<usize>],
) -> impl Iterator<Item = StrongsNumber> + 'a {
    verse
        .tagged
        .iter()
        .filter(|(r, _)| marks.iter().any(|m| m.start < r.end && r.start < m.end))
        .flat_map(|(_, numbers)| numbers.iter().map(|n| n.entry()))
}

/// The three numbers carried in the most verses, with the lexicon's words for them.
fn top_matches(library: &Library, carried: HashMap<StrongsNumber, u32>) -> Vec<StrongsMatch> {
    let mut counted: Vec<_> = carried.into_iter().collect();
    counted.sort_by_key(|(n, count)| (std::cmp::Reverse(*count), n.to_string()));
    counted
        .into_iter()
        .take(3)
        .map(|(number, count)| {
            let entry = library.get_lexicon_entry(&number.to_string(), None).ok();
            StrongsMatch {
                number: number.to_string(),
                count,
                headword: entry.as_ref().and_then(|e| e.headword.clone()),
                transliteration: entry.and_then(|e| e.transliteration),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use tantivy::collector::Count;
    use tantivy::doc;

    use super::*;

    #[test]
    fn a_long_verse_with_a_no_break_space_can_be_cut() {
        for space in ['\u{a0}', '\u{202f}'] {
            let text = format!(
                "{}a{space}{}lumiere {}",
                "word ".repeat(100),
                "b".repeat(78),
                "word ".repeat(100)
            );
            let first = text.find("lumiere").unwrap();
            let (from, to) = window(&text, first);
            assert!(text.get(from..to).unwrap().contains("lumiere"));
        }
    }

    #[test]
    fn a_word_typed_without_its_accents_is_still_found_with_other_forms() {
        let french = Stemming::for_language("fr").unwrap();
        // The stemmer takes the two spellings apart differently.
        assert_ne!(french.stem("lumière"), french.stem("lumiere"));
        let verse = "La lumière fut.";
        let (schema, f) = index::schema();
        let index = Index::create_in_ram(schema);
        index::register(&index);
        let mut writer = index.writer_with_num_threads(1, 30_000_000).unwrap();
        writer
            .add_document(doc!(f.text => verse, f.stem => french.stems(verse)))
            .unwrap();
        writer.commit().unwrap();
        let searcher = index.reader().unwrap().searcher();
        let sought = Sought::read(SearchMode::Words, Match::All, "lumiere", Some(&french))
            .unwrap()
            .unwrap();
        let (needed, _) = sought.queries(f).unwrap();
        assert_eq!(searcher.search(&*needed, &Count).unwrap(), 1);
        let verse = VerseText {
            text: verse.to_owned(),
            tagged: Vec::new(),
        };
        let marked: Vec<_> = sought
            .marks(&verse, Some(&french))
            .into_iter()
            .filter_map(|r| verse.text.get(r))
            .collect();
        assert_eq!(marked, ["lumière"]);
    }
}
