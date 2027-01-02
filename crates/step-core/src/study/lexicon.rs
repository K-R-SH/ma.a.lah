//! Lexicon entries: a Strong's number looked up in the installed lexicon of its language and cut
//! into the parts the word panel shows.
//!
//! The source text of an entry is split by plain rules and nothing else is done to it, so the parts
//! put back together are the entry's own text (see [`Split::text`] and the reassembly test):
//!
//! 1. Trailing lines `see GREEK for 25` / `see HEBREW for 0226` become `see`.
//! 2. The text after the first `:--` is `renderings`, the list of English words the KJV uses.
//! 3. The first clause of what is left, up to the first `;`, is the `etymology` when it names a
//!    Strong's number (`from 507`). Otherwise there is none and the clause stays in the meaning.
//! 4. The rest is the `meaning`.
//!
//! A number is made a link only when the lexicon of its language has that entry.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};

use jsword_rs::osis::{self, Document, Node};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::step_lexicon::{self, Sense, STEP_LEXICON, STEP_LEXICON_NAME};
use super::strongs::{StrongsLanguage, StrongsNumber};
use crate::error::{Error, ErrorCode, Result};
use crate::library::{kind_of, Library, ModuleKind};
use crate::reading::{read_err, Handle};

/// A run of entry text, or a Strong's number that opens another entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Piece {
    Text {
        text: String,
    },
    /// `text` is the number as the entry writes it (`0226`), `number` as it is shown (`H226`).
    Link {
        text: String,
        number: String,
    },
}

impl Piece {
    fn text(s: &str) -> Piece {
        Piece::Text { text: s.to_owned() }
    }

    #[cfg(test)]
    fn source(&self) -> &str {
        match self {
            Piece::Text { text } | Piece::Link { text, .. } => text,
        }
    }
}

/// A lexicon the word panel can show a language's numbers from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LexiconSource {
    /// `step`, or a lexicon module's id.
    pub id: String,
    pub name: String,
}

/// A Strong's number's lexicon entry, ready to draw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LexiconEntry {
    /// The lexicon module it came from.
    pub module: String,
    /// Its description, for the line that names the source.
    pub module_name: String,
    /// `G509`.
    pub number: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub headword: Option<String>,
    /// Who the headword is by, when it is not the lexicon's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub headword_source: Option<String>,
    /// Whether the Hebrew Bible has the number as a verb: the KJV's verb codes belong to one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub hebrew_verb: bool,
    /// The numbers STEP's lexicon gives as related words (`G26`), without its stop words.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub related: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub transliteration: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pronunciation: Option<String>,
    /// `from 507`, with the number as a link. Empty when the entry has no such clause.
    pub etymology: Vec<Piece>,
    pub meaning: Vec<Piece>,
    /// The text after `:--`: Strong's list of the English words the KJV renders the word with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub renderings: Option<String>,
    /// The `see GREEK for 25` lines at the end of the entry, as one run of pieces.
    pub see: Vec<Piece>,
    /// STEP's senses of the number. Empty for a lexicon module's entry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<Sense>>")]
    pub senses: Vec<Sense>,
    /// The lexicon `etymology`, `meaning`, `renderings` and `see` are from, when it is not
    /// `module_name`: STEP's Hebrew entries have no meaning of their own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub meaning_source: Option<String>,
}

/// What the source entry holds before it is cut.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Source {
    pub headword: Option<String>,
    pub transliteration: Option<String>,
    pub pronunciation: Option<String>,
    /// The definition with line wraps collapsed.
    pub body: String,
}

/// The parts of a definition.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Split {
    pub etymology: Vec<Piece>,
    pub meaning: Vec<Piece>,
    pub renderings: Option<String>,
    pub see: Vec<Piece>,
}

#[cfg(test)]
impl Split {
    /// The parts put back in the order of the source, without the white space around `;` and `:--`.
    pub(crate) fn text(&self) -> String {
        let join = |p: &[Piece]| p.iter().map(Piece::source).collect::<String>();
        let mut out = join(&self.etymology);
        if !self.etymology.is_empty() {
            out.push(';');
        }
        out.push_str(&join(&self.meaning));
        if let Some(r) = &self.renderings {
            out.push_str(":--");
            out.push_str(r);
        }
        out.push_str(&join(&self.see));
        out
    }
}

pub(crate) fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn nonempty(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}

// ---------------------------------------------------------------------------------------------
// Reading the entry document

/// A TEI entry (StrongsGreek): `orth` is the headword, `orth type="trans"` the transliteration,
/// `pron` the pronunciation and `def` the definition. `orth type="writing"` is an old spelling of
/// the Greek in Latin letters and is not shown.
pub(crate) fn source_from_tei(doc: &Document) -> Source {
    fn go(nodes: &[Node], out: &mut Source, def: &mut Option<String>) {
        for n in nodes {
            match n {
                Node::Orth(o) => {
                    let text = collapse(&osis::plain_text(&o.children));
                    match o.kind.as_deref() {
                        None if out.headword.is_none() => out.headword = nonempty(text),
                        Some("trans") if out.transliteration.is_none() => {
                            out.transliteration = nonempty(text);
                        }
                        _ => {}
                    }
                }
                Node::Pron(p) if out.pronunciation.is_none() => {
                    let text = osis::plain_text(&p.children).replace(['{', '}'], "");
                    out.pronunciation = nonempty(collapse(&text));
                }
                Node::Def(d) => {
                    let text = collapse(&osis::plain_text(&d.children));
                    match def {
                        Some(prev) => *prev = collapse(&format!("{prev} {text}")),
                        None => *def = Some(text),
                    }
                }
                Node::Entry(e) => go(&e.children, out, def),
                _ => {}
            }
        }
    }
    let mut out = Source::default();
    let mut def = None;
    go(&doc.nodes, &mut out, &mut def);
    if let Some((word, rest)) = foreign_entry(&doc.nodes).filter(|_| out.headword.is_none()) {
        // Dodson has the word, then its grammar, then the definition: all of it is shown.
        out.headword = nonempty(word);
        def = Some(rest);
    }
    out.body = def.unwrap_or_else(|| collapse(&osis::plain_text(&doc.nodes)));
    tidy_alternatives(&mut out);
    out
}

/// The word of an entry that opens with it in a `foreign` element, and the text after it.
fn foreign_entry(nodes: &[Node]) -> Option<(String, String)> {
    let inner = match nodes {
        [Node::Entry(e)] => e.children.as_slice(),
        other => other,
    };
    let (first, rest) = inner.split_first()?;
    match first {
        Node::Unknown(u) if u.tag == "foreign" => {
            let rest: Vec<String> = rest
                .iter()
                .map(|n| osis::plain_text(std::slice::from_ref(n)))
                .collect();
            Some((
                collapse(&osis::plain_text(&u.children)),
                collapse(&rest.join(" ")),
            ))
        }
        _ => None,
    }
}

/// The Chinese notes in `StrongsGreek` pronunciations, in the words Strong's dictionary uses, a
/// longer note before any it contains. A note that begins with a comma is set off by one.
const CHINESE_NOTES: &[(&str, &str)] = &[
    ("在有气号之前用", ", and (before an aspirate)"),
    ("在某些时态亦作", "also (in certain tenses) prolonged"),
    ("在母音前用", ", also (before a vowel)"),
    ("或 母音前用", ", or (before a vowel)"),
    ("或 用于母音前 vowel", ", or (before a vowel)"),
    ("包括阴性的", ", including the feminine"),
    ("包括阴性", ", including the feminine"),
    ("包含阴性", ", including the feminine"),
    ("包括其比较级", ", including the comparative"),
    ("和其比较级", ", including the comparative"),
    ("和中性的", ", and the neuter"),
    ("及中性", ", and the neuter"),
    ("或是扩充型的", ", or prolonged"),
    ("或是简缩的", ", or simpler"),
    ("或缩写型", ", or contracted"),
    ("或 缩简型", ", or (shorter)"),
    ("或 变化形", ", or (by variation)"),
    ("or 扩展型", ", or prolongation"),
    ("和小词", ", and the diminutive"),
    ("和 elatton", "or"),
    ("和 pentho", ", and"),
    ("包括", ", including the forms"),
    ("中性型", ", or neuter"),
    ("中性", ", or neuter"),
    ("阴性", ", or feminine"),
    ("或是", "or"),
    ("或", "or"),
    ("和", "and"),
];

/// Words that bring in one more form the pronunciation does not have yet.
const MORE_FORMS: &[&str] = &["and the neuter", "and neuter", "or contracted"];

/// Words that may stand between two forms the pronunciation already has.
const BETWEEN_FORMS: &[&str] = &[
    "",
    "or",
    "and",
    "and the neuter",
    "and neuter",
    "and (before an aspirate)",
    "including the comparative",
];

fn is_cjk(c: char) -> bool {
    ('\u{3400}'..='\u{9fff}').contains(&c)
}

/// Some `StrongsGreek` entries give several forms, explained in Chinese in the pronunciation
/// (`ek 或 母音前用 ex ex`), and repeat the further forms at the start of the definition
/// (`or ex ex a primary preposition`). Say the note in English and drop the repeat.
fn tidy_alternatives(s: &mut Source) {
    split_pronunciation(s);
    let Some(raw) = s.pronunciation.as_ref().filter(|p| p.contains(is_cjk)) else {
        return;
    };
    // without the module's own brackets, so that only those of the English notes remain
    let raw = collapse(&raw.replace(['(', ')', '{', '}', '，', ';'], " "));
    // mark where each note stands: the words after a mark are a further form
    let marked = CHINESE_NOTES
        .iter()
        .enumerate()
        .fold(raw, |text, (i, (chinese, _))| {
            // the word after "和" in a longer key only picks the English: it stays a form
            let kept = chinese.strip_prefix("和 ").unwrap_or_default();
            text.replace(chinese, &format!("\u{1}{i}\u{1} {kept}"))
        });
    let mut pron = String::new();
    let mut forms: Vec<Vec<String>> = Vec::new();
    for (i, part) in marked.split('\u{1}').enumerate() {
        if i % 2 == 1 {
            let note = part.parse().ok().and_then(|n: usize| CHINESE_NOTES.get(n));
            let english = note.map_or("", |(_, english)| english);
            if !english.starts_with(',') {
                pron.push(' ');
            }
            pron.push_str(english);
            continue;
        }
        let words = collapse(&part.replace(is_cjk, " "));
        if i > 0 && !words.is_empty() {
            forms.push(words.split(' ').map(str::to_owned).collect());
        }
        pron.push(' ');
        pron.push_str(&words);
    }
    let mut pron = collapse(&pron).replace(" ,", ",").replace(",,", ",");
    drop_repeated_forms(&mut s.body, &mut pron, &forms);
    s.pronunciation = nonempty(pron);
}

/// One entry (G3958) has its pronunciation, note and all, in the place of the transliteration:
/// `"3958 pascho {pas'-kho} 包括 (…)`.
fn split_pronunciation(s: &mut Source) {
    if s.pronunciation.is_some() {
        return;
    }
    let Some(line) = s.transliteration.as_ref().filter(|t| t.contains(is_cjk)) else {
        return;
    };
    let line = line.trim_start_matches(|c: char| c == '"' || c.is_ascii_digit() || c == ' ');
    if let Some((word, rest)) = line.split_once(' ') {
        let (word, rest) = (word.to_owned(), rest.to_owned());
        s.transliteration = Some(word);
        s.pronunciation = Some(rest);
    }
}

/// Take from the start of the definition the forms that the pronunciation gives. A further form
/// that only the definition has (`and the neuter tode tod'-e`) moves to the pronunciation.
fn drop_repeated_forms(body: &mut String, pron: &mut String, forms: &[Vec<String>]) {
    let bare = |w: &str| w.trim_matches([',', ';', '(', ')']).to_owned();
    let words: Vec<String> = body.split_whitespace().map(str::to_owned).collect();
    let starts = |at: usize, phrase: &str| {
        let n = phrase.split_whitespace().count();
        let found = words.get(at..at + n).is_some_and(|w| {
            w.iter()
                .map(|w| bare(w))
                .eq(phrase.split_whitespace().map(bare))
        });
        found.then_some(at + n)
    };
    let mut at = 0;
    loop {
        let known = BETWEEN_FORMS.iter().find_map(|between| {
            let after = starts(at, between)?;
            forms.iter().find_map(|f| starts(after, &f.join(" ")))
        });
        if let Some(next) = known {
            at = next;
            continue;
        }
        // one more form and how to say it: two words after the words that bring it in
        let more = MORE_FORMS.iter().filter(|_| at > 0).find_map(|between| {
            let after = starts(at, between)?;
            let form = words.get(after..after + 2)?.join(" ");
            Some((after + 2, format!(", {between} {}", bare_end(&form))))
        });
        let Some((next, said)) = more else {
            break;
        };
        pron.push_str(&said);
        at = next;
    }
    if let Some(rest) = words.get(at..).filter(|_| at > 0) {
        *body = rest.join(" ");
    }
}

fn bare_end(s: &str) -> &str {
    s.trim_end_matches([',', ';'])
}

/// A plain-text entry (StrongsHebrew): the first line is `776  'erets  eh'-rets`, number,
/// transliteration and pronunciation separated by two spaces, and the definition follows.
pub(crate) fn source_from_plain(doc: &Document) -> Source {
    let mut lines: Vec<String> = vec![String::new()];
    for n in &doc.nodes {
        match n {
            Node::Text { text } => {
                if let Some(line) = lines.last_mut() {
                    line.push_str(text);
                }
            }
            _ => lines.push(String::new()),
        }
    }
    let first = lines.iter().enumerate().find(|(_, l)| !l.trim().is_empty());
    let Some((first, header)) = first else {
        return Source::default();
    };
    let header = header.trim();
    let starts_with_number = header.chars().next().is_some_and(|c| c.is_ascii_digit());
    if !starts_with_number {
        return Source {
            body: collapse(&lines.join(" ")),
            ..Source::default()
        };
    }
    let parts: Vec<&str> = header
        .split("  ")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let (translit, pron) = match parts.as_slice() {
        [_, t, p] => (Some(*t), Some(*p)),
        [_, t] => (Some(*t), None),
        _ => {
            let words: Vec<&str> = header.split_whitespace().skip(1).collect();
            match words.as_slice() {
                [] => (None, None),
                [t] => (Some(*t), None),
                [t, p] => (Some(*t), Some(*p)),
                [first, .., p] => (Some(*first), Some(*p)),
            }
        }
    };
    Source {
        headword: None,
        transliteration: translit.map(str::to_owned),
        pronunciation: pron.map(str::to_owned),
        body: collapse(&lines.get(first + 1..).unwrap_or_default().join(" ")),
    }
}

// ---------------------------------------------------------------------------------------------
// Cutting the definition

/// Runs of digits that stand alone in the text: not part of a word or a longer number.
fn numbers_in(text: &str) -> Vec<(usize, usize, u32)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(byte) = bytes.get(i) {
        if !byte.is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        let before = text.get(..start).and_then(|t| t.chars().next_back());
        let after = text.get(i..).and_then(|t| t.chars().next());
        let alone =
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric);
        if alone && i - start <= 6 {
            if let Some(Ok(n)) = text.get(start..i).map(str::parse::<u32>) {
                if n > 0 {
                    out.push((start, i, n));
                }
            }
        }
    }
    out
}

fn contains_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_alphabetic())
        .any(|w| w.eq_ignore_ascii_case(word))
}

/// `see GREEK for 25` as a whole: the language and the digits.
fn parse_see(line: &str) -> Option<(StrongsLanguage, &str)> {
    let rest = line.strip_prefix("see ")?;
    let (language, rest) = if let Some(r) = rest.strip_prefix("GREEK for ") {
        (StrongsLanguage::Greek, r)
    } else {
        (StrongsLanguage::Hebrew, rest.strip_prefix("HEBREW for ")?)
    };
    (!rest.is_empty() && rest.len() <= 6 && rest.bytes().all(|b| b.is_ascii_digit()))
        .then_some((language, rest))
}

/// Cut a collapsed definition into its parts. `own` is the language of the lexicon the entry is
/// from, `has` says whether a lexicon has an entry for a number.
pub(crate) fn split_body(
    body: &str,
    own: StrongsLanguage,
    has: &dyn Fn(StrongsNumber) -> bool,
) -> Split {
    // 1. trailing "see ... for N" lines, from the end
    let mut head = body.trim();
    let mut see_lines: Vec<(StrongsLanguage, &str)> = Vec::new();
    while let Some(at) = head.rfind("see ") {
        let Some((rest, line)) = head.split_at_checked(at) else {
            break;
        };
        match parse_see(line) {
            Some(l) if at == 0 || rest.ends_with(' ') => {
                see_lines.push(l);
                head = rest.trim_end();
            }
            _ => break,
        }
    }
    see_lines.reverse();
    let mut see = Vec::new();
    for (language, digits) in &see_lines {
        see.push(Piece::text(&format!(
            " see {} for ",
            language.name().to_uppercase()
        )));
        let number = StrongsNumber::new(*language, digits.parse().unwrap_or(0));
        see.push(if number.number > 0 && has(number) {
            Piece::Link {
                text: (*digits).to_owned(),
                number: number.to_string(),
            }
        } else {
            Piece::text(digits)
        });
    }

    // 2. the renderings
    let (before, renderings) = match head.split_once(":--") {
        Some((before, after)) => (before, nonempty(after.trim().to_owned())),
        None => (head, None),
    };
    let had_marker = head.contains(":--");
    // keep the marker even when nothing follows it, so the text is not changed
    let renderings = match (renderings, had_marker) {
        (None, true) => Some(String::new()),
        (r, _) => r,
    };

    // 3. the etymology clause
    let mut etymology = Vec::new();
    let mut meaning = before.trim();
    if let Some((clause, rest)) = before.split_once(';') {
        let clause = clause.trim();
        if !numbers_in(clause).is_empty() {
            let language = match own {
                StrongsLanguage::Greek if contains_word(clause, "Hebrew") => {
                    StrongsLanguage::Hebrew
                }
                StrongsLanguage::Hebrew if contains_word(clause, "Greek") => StrongsLanguage::Greek,
                other => other,
            };
            etymology = link_numbers(clause, language, has);
            meaning = rest.trim();
        }
    }
    Split {
        etymology,
        meaning: if meaning.is_empty() {
            Vec::new()
        } else {
            vec![Piece::text(meaning)]
        },
        renderings,
        see,
    }
}

/// The text with each stand-alone number made a link when `has` knows the entry.
fn link_numbers(
    text: &str,
    language: StrongsLanguage,
    has: &dyn Fn(StrongsNumber) -> bool,
) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut at = 0;
    let push_text = |out: &mut Vec<Piece>, s: &str| {
        if s.is_empty() {
            return;
        }
        if let Some(Piece::Text { text }) = out.last_mut() {
            text.push_str(s);
        } else {
            out.push(Piece::text(s));
        }
    };
    for (start, end, n) in numbers_in(text) {
        let number = StrongsNumber::new(language, n);
        push_text(&mut out, text.get(at..start).unwrap_or_default());
        if has(number) {
            out.push(Piece::Link {
                text: text.get(start..end).unwrap_or_default().to_owned(),
                number: number.to_string(),
            });
        } else {
            push_text(&mut out, text.get(start..end).unwrap_or_default());
        }
        at = end;
    }
    push_text(&mut out, text.get(at..).unwrap_or_default());
    out
}

// ---------------------------------------------------------------------------------------------
// Hebrew headwords

#[expect(
    clippy::expect_used,
    reason = "the table is built into the crate, and tests read it"
)]
/// `StrongsHebrew` has no headword in Hebrew letters; these are the Open Scriptures Hebrew Lexicon's.
fn hebrew_headword(number: u32) -> Option<&'static str> {
    #[derive(Deserialize)]
    struct Headwords {
        codes: HashMap<String, String>,
    }
    static TABLE: OnceLock<HashMap<String, String>> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            let t: Headwords =
                serde_json::from_str(include_str!("../../data/headwords-hebrew.json"))
                    .expect("the table is built by tools/morphology/build.py");
            t.codes
        })
        .get(&number.to_string())
        .map(String::as_str)
}

const HEADWORD_SOURCE: &str = "Open Scriptures Hebrew Lexicon (CC BY 4.0)";

// ---------------------------------------------------------------------------------------------
// The library

fn feature_of(language: StrongsLanguage) -> &'static str {
    match language {
        StrongsLanguage::Greek => "GreekDef",
        StrongsLanguage::Hebrew => "HebrewDef",
    }
}

fn strongs_id(language: StrongsLanguage) -> &'static str {
    match language {
        StrongsLanguage::Greek => "StrongsGreek",
        StrongsLanguage::Hebrew => "StrongsHebrew",
    }
}

/// The entry of a number in one lexicon, `None` when it has none. A placeholder (tense codes such
/// as G5707 hold `@@@@5707`) is no entry. An entry that only links to another key (Abbott-Smith
/// files its entries under the word) is read from there; a link there is not followed.
fn source_in(h: &Handle, number: StrongsNumber) -> Result<Option<Source>> {
    let Some(source) = source_at(h, &number.lexicon_key())? else {
        return Ok(None);
    };
    let source = match source.body.strip_prefix("@LINK") {
        Some(key) => source_at(h, key.trim())?,
        None => Some(source),
    };
    Ok(source.filter(|s| !s.body.starts_with("@@@@") && !s.body.starts_with("@LINK")))
}

fn source_at(h: &Handle, key: &str) -> Result<Option<Source>> {
    let doc = match h.module.read_entry_doc(key) {
        Ok(doc) => doc,
        Err(jsword_rs::error::Error::KeyNotFound { .. }) => return Ok(None),
        Err(e) => return Err(read_err(h.id(), e)),
    };
    let tei = h
        .module
        .conf()
        .get("SourceType")
        .is_some_and(|s| s.eq_ignore_ascii_case("TEI") || s.eq_ignore_ascii_case("OSIS"));
    let source = if tei {
        source_from_tei(&doc)
    } else {
        source_from_plain(&doc)
    };
    Ok(Some(source))
}

impl Library {
    /// The lexicons that serve a language: the installed lexicon modules that declare `GreekDef` or
    /// `HebrewDef`. The one that is read comes first (the one that comes with the app, then the
    /// first by module id), then Strong's own, which is asked for what the first one lacks.
    fn lexicons_for(&self, language: StrongsLanguage) -> Result<Vec<String>> {
        let manifest = self.bundled_manifest();
        let mut ids: Vec<(bool, String)> = self
            .discover()?
            .iter()
            .filter(|i| kind_of(i) == ModuleKind::Lexicon)
            .filter(|i| {
                i.conf
                    .get_all("Feature")
                    .iter()
                    .any(|f| f == feature_of(language))
            })
            .map(|i| {
                let id = i.id().to_owned();
                let included = manifest.as_ref().is_some_and(|m| m.get(&id).is_some());
                (!included, id)
            })
            .collect();
        ids.sort();
        let mut ids: Vec<String> = ids.into_iter().map(|(_, id)| id).collect();
        if let Some(others) = ids.get_mut(1..) {
            others.sort_by_key(|id| id != strongs_id(language));
        }
        Ok(ids)
    }

    /// The first lexicon of the number's language that has an entry for it. One that cannot be
    /// read is passed over; its error is returned only when no other has the entry.
    fn entry_of(&self, number: StrongsNumber) -> Result<Option<(Arc<Handle>, Source)>> {
        let mut failed = None;
        for id in self.lexicons_for(number.language)? {
            let read = self
                .opened_module(&id)
                .and_then(|h| Ok(source_in(&h, number)?.map(|source| (h, source))));
            match read {
                Ok(Some(found)) => return Ok(Some(found)),
                Ok(None) => {}
                Err(e) => failed = failed.or(Some(e)),
            }
        }
        failed.map_or(Ok(None), Err)
    }

    /// The lexicons the word panel offers for a language: STEP's, then the installed ones.
    pub fn list_lexicons(&self, language: StrongsLanguage) -> Result<Vec<LexiconSource>> {
        let mut out = vec![LexiconSource {
            id: STEP_LEXICON.to_owned(),
            name: STEP_LEXICON_NAME.to_owned(),
        }];
        for id in self.lexicons_for(language)? {
            let name = self
                .opened_module(&id)
                .map_or_else(|_| id.clone(), |h| h.description.clone());
            out.push(LexiconSource { id, name });
        }
        Ok(out)
    }

    /// The lexicon entry of a Strong's number (`G509`, `H07225`, `G2424I`).
    ///
    /// With no `source`, from the installed lexicon of its language, or from another that has it.
    /// `step` is STEP's lexicon; a module id is that module alone, and STEP's when the module is
    /// not installed for the language. A chosen lexicon that lacks the number is an error: another
    /// is never read in its place.
    pub fn get_lexicon_entry(&self, strongs: &str, source: Option<&str>) -> Result<LexiconEntry> {
        let Some(number) = StrongsNumber::parse(strongs) else {
            return Err(Error::new(
                ErrorCode::NoSuchEntry,
                format!("{strongs:?} is not a Strong's number."),
            ));
        };
        // The letter is kept: it says which of STEP's senses the entry is headed by. Lexicons and
        // tables are read by the number without it.
        match source {
            None => self.module_entry(number, None),
            Some(id) if self.lexicons_for(number.language)?.iter().any(|i| i == id) => {
                self.module_entry(number, Some(id))
            }
            Some(_) => self.step_entry(number),
        }
    }

    /// STEP's entry. Where it has no meaning (Hebrew), the installed lexicon's is added and named.
    fn step_entry(&self, number: StrongsNumber) -> Result<LexiconEntry> {
        let senses = step_lexicon::senses(number);
        // the headword of the word's own sense, or else of the first
        let Some(first) = own_sense(&senses, number) else {
            return Err(Error::new(
                ErrorCode::NoSuchEntry,
                format!("{STEP_LEXICON_NAME} has no entry for {number}."),
            ));
        };
        let own = senses.iter().any(|s| !s.meaning.is_empty());
        // without a lexicon that has the number, the entry is shown without a meaning
        let other = (!own)
            .then(|| self.module_entry(number, None).ok())
            .flatten();
        let mut entry = LexiconEntry {
            module: STEP_LEXICON.to_owned(),
            module_name: STEP_LEXICON_NAME.to_owned(),
            number: number.to_string(),
            headword: nonempty(first.headword.clone()),
            headword_source: None,
            hebrew_verb: number.language == StrongsLanguage::Hebrew
                && is_hebrew_verb(number.number),
            related: related_numbers(&number.entry().to_string()),
            transliteration: nonempty(first.transliteration.clone()),
            pronunciation: None,
            etymology: Vec::new(),
            meaning: Vec::new(),
            renderings: None,
            see: Vec::new(),
            meaning_source: None,
            senses,
        };
        if let Some(other) = other {
            entry.etymology = other.etymology;
            entry.meaning = other.meaning;
            entry.renderings = other.renderings;
            entry.see = other.see;
            entry.meaning_source = Some(other.module_name);
        }
        Ok(entry)
    }

    /// The entry from a lexicon module: from `only`, or else from the first that has it.
    fn module_entry(&self, number: StrongsNumber, only: Option<&str>) -> Result<LexiconEntry> {
        let Some(first) = self.lexicons_for(number.language)?.into_iter().next() else {
            return Err(Error::new(
                ErrorCode::NoLexicon,
                format!(
                    "No {} lexicon is installed. Install one from the Library to see {number}.",
                    number.language.name()
                ),
            ));
        };
        let read = match only {
            Some(id) => {
                let h = self.opened_module(id)?;
                source_in(&h, number)?.map(|source| (h, source))
            }
            None => self.entry_of(number)?,
        };
        let Some((h, source)) = read else {
            return Err(Error::new(
                ErrorCode::NoSuchEntry,
                format!("{} has no entry for {number}.", only.unwrap_or(&first)),
            ));
        };
        // each number an entry mentions is looked for once
        let found: RefCell<HashMap<(StrongsLanguage, u32), bool>> = RefCell::new(HashMap::new());
        let has = |n: StrongsNumber| {
            *found
                .borrow_mut()
                .entry((n.language, n.number))
                .or_insert_with(|| match only {
                    // a chosen lexicon is read alone, so a link must lead to its own entry
                    Some(id) if n.language == number.language => self
                        .opened_module(id)
                        .and_then(|h| source_in(&h, n))
                        .is_ok_and(|source| source.is_some()),
                    _ => self.entry_of(n).ok().flatten().is_some(),
                })
        };
        // The cutting rules are written for Strong's own entries. In another lexicon's they would
        // take a verse number for a Strong's number, so its entry is shown whole.
        let split = if h.id() == strongs_id(number.language) {
            split_body(&source.body, number.language, &has)
        } else {
            Split {
                meaning: vec![Piece::text(&source.body)],
                ..Split::default()
            }
        };
        let added = match number.language {
            StrongsLanguage::Hebrew if source.headword.is_none() => hebrew_headword(number.number),
            _ => None,
        };
        let mut headword = source.headword;
        let mut transliteration = source.transliteration;
        let mut headword_source = None;
        if headword.is_none() {
            if let Some(word) = added {
                headword = Some(word.to_owned());
                headword_source = Some(HEADWORD_SOURCE.to_owned());
            } else if let Some(sense) = own_sense(&step_lexicon::senses(number), number) {
                // a Greek lexicon filed under the word, as Abbott-Smith is, gives none
                headword = nonempty(sense.headword.clone());
                transliteration =
                    transliteration.or_else(|| nonempty(sense.transliteration.clone()));
                headword_source = Some(STEP_LEXICON_NAME.to_owned());
            }
        }
        Ok(LexiconEntry {
            module: h.id().to_owned(),
            module_name: h.description.clone(),
            number: number.to_string(),
            headword,
            headword_source,
            hebrew_verb: number.language == StrongsLanguage::Hebrew
                && is_hebrew_verb(number.number),
            related: related_numbers(&number.entry().to_string()),
            transliteration,
            pronunciation: source.pronunciation,
            etymology: split.etymology,
            meaning: split.meaning,
            renderings: split.renderings,
            see: split.see,
            senses: Vec::new(),
            meaning_source: None,
        })
    }
}

/// The sense with the number's letter, or else the first.
fn own_sense(senses: &[Sense], number: StrongsNumber) -> Option<&Sense> {
    let lettered = number.to_string();
    senses
        .iter()
        .find(|s| s.number == lettered)
        .or_else(|| senses.first())
}

#[expect(
    clippy::expect_used,
    reason = "the table is built into the crate, and tests read it"
)]
/// Whether the Hebrew Bible has the number as a verb (`data/morphology-verbs.json`).
fn is_hebrew_verb(number: u32) -> bool {
    #[derive(serde::Deserialize)]
    struct Verbs {
        verbs: HashSet<u32>,
    }
    static VERBS: OnceLock<HashSet<u32>> = OnceLock::new();
    VERBS
        .get_or_init(|| {
            let v: Verbs = serde_json::from_str(include_str!("../../data/morphology-verbs.json"))
                .expect("the list is built by tools/morphology/verb_numbers.py");
            v.verbs
        })
        .contains(&number)
}

#[expect(
    clippy::expect_used,
    reason = "the table is built into the crate, and tests read it"
)]
/// The related numbers of `G25` (`data/related-strongs.json`).
pub(crate) fn related_numbers(number: &str) -> Vec<String> {
    #[derive(serde::Deserialize)]
    struct Related {
        numbers: HashMap<String, Vec<String>>,
    }
    static RELATED: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    let table = RELATED.get_or_init(|| {
        let r: Related = serde_json::from_str(include_str!("../../data/related-strongs.json"))
            .expect("the table is built by tools/lexicon/related_words.py");
        r.numbers
    });
    table.get(number).cloned().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsword_rs::osis;

    fn none(_: StrongsNumber) -> bool {
        false
    }

    fn all(_: StrongsNumber) -> bool {
        true
    }

    #[test]
    fn related_numbers_are_those_step_lists() {
        assert_eq!(related_numbers("G25"), ["G26", "G27"]);
        assert_eq!(related_numbers("G2532"), Vec::<String>::new());
    }

    /// STEP flags a sense such as "wife of Peter" as a stop word, not Peter (G4074) or `father` (H1).
    #[test]
    fn a_flagged_sense_does_not_drop_its_number() {
        assert!(related_numbers("G2786").contains(&"G4074".to_owned()));
        assert!(related_numbers("H2").contains(&"H1".to_owned()));
    }

    #[test]
    fn verbs_are_told_from_other_hebrew_numbers() {
        // to create and to be angry; the eyes and the object marker
        assert!(is_hebrew_verb(1254));
        assert!(is_hebrew_verb(2734));
        assert!(!is_hebrew_verb(5869));
        assert!(!is_hebrew_verb(853));
    }

    #[test]
    fn etymology_renderings_and_see_lines_are_cut_out() {
        let body =
            "from 756; (properly abstract) a commencement:--beginning, corner. see GREEK for 756";
        let s = split_body(body, StrongsLanguage::Greek, &all);
        assert_eq!(
            s.etymology,
            vec![
                Piece::text("from "),
                Piece::Link {
                    text: "756".into(),
                    number: "G756".into()
                }
            ]
        );
        assert_eq!(
            s.meaning,
            vec![Piece::text("(properly abstract) a commencement")]
        );
        assert_eq!(s.renderings.as_deref(), Some("beginning, corner."));
        assert_eq!(
            s.see,
            vec![
                Piece::text(" see GREEK for "),
                Piece::Link {
                    text: "756".into(),
                    number: "G756".into()
                }
            ]
        );
    }

    #[test]
    fn a_number_without_an_entry_stays_text() {
        let s = split_body("from 756; a thing", StrongsLanguage::Greek, &none);
        assert_eq!(s.etymology, vec![Piece::text("from 756")]);
        let s = split_body("a thing see HEBREW for 0226", StrongsLanguage::Greek, &none);
        assert_eq!(
            s.see,
            vec![Piece::text(" see HEBREW for "), Piece::text("0226")]
        );
    }

    #[test]
    fn a_first_clause_without_a_number_is_meaning() {
        let s = split_body(
            "from an unused root probably meaning to be firm; the earth:--land.",
            StrongsLanguage::Hebrew,
            &all,
        );
        assert_eq!(s.etymology, []);
        assert_eq!(
            s.meaning,
            vec![Piece::text(
                "from an unused root probably meaning to be firm; the earth"
            )]
        );
        assert_eq!(s.renderings.as_deref(), Some("land."));
    }

    #[test]
    fn no_marker_means_no_renderings() {
        let s = split_body(
            "a letter: --Alpha. Often used",
            StrongsLanguage::Greek,
            &all,
        );
        assert_eq!(s.renderings, None);
        assert_eq!(s.meaning.len(), 1);
        // a trailing marker is kept, so the text is not changed
        let s = split_body("a thing:--", StrongsLanguage::Greek, &all);
        assert_eq!(s.text(), "a thing:--");
    }

    #[test]
    fn hebrew_origin_numbers_in_a_greek_entry_are_hebrew() {
        let s = split_body(
            "of Hebrew origin (175); Aaron:--Aaron. see HEBREW for 0175",
            StrongsLanguage::Greek,
            &|n| n.language == StrongsLanguage::Hebrew && n.number == 175,
        );
        assert_eq!(
            s.etymology[1],
            Piece::Link {
                text: "175".into(),
                number: "H175".into()
            }
        );
        // and the Greek entry 175 is not offered
        let s = split_body(
            "of Hebrew origin (175); Aaron",
            StrongsLanguage::Greek,
            &|n| n.language == StrongsLanguage::Greek,
        );
        assert_eq!(s.etymology, vec![Piece::text("of Hebrew origin (175)")]);
    }

    #[test]
    fn numbers_inside_words_or_longer_numbers_are_not_links() {
        let s = split_body(
            "from G25x1 and 12ab and 1234567; text",
            StrongsLanguage::Greek,
            &all,
        );
        assert!(s.etymology.is_empty(), "{:?}", s.etymology);
        let s = split_body("from 25a; text", StrongsLanguage::Greek, &all);
        assert_eq!(s.etymology, []);
    }

    #[test]
    fn see_lines_in_the_middle_stay_text() {
        let s = split_body("see GREEK for 25 more text", StrongsLanguage::Greek, &all);
        assert_eq!(s.see, []);
        assert_eq!(s.text(), "see GREEK for 25 more text");
        // two lines at the end, in order
        let s = split_body(
            "x see GREEK for 25 see HEBREW for 03",
            StrongsLanguage::Greek,
            &all,
        );
        assert_eq!(s.see.len(), 4);
        assert_eq!(s.text(), "x see GREEK for 25 see HEBREW for 03");
    }

    #[test]
    fn tei_entry_gives_headword_transliteration_and_pronunciation() {
        let raw = "<orth>ζωή</orth><lb/>\n<orth type=\"writing\">zwhv</orth> <orth rend=\"bold\" type=\"trans\">zoe</orth> <pron rend=\"italic\">{dzo-ay'}</pron>\n<def>\n from 2198; life\n (literally)\n</def>\n\n</entryFree>";
        let s = source_from_tei(&osis::parse(raw));
        assert_eq!(s.headword.as_deref(), Some("ζωή"));
        assert_eq!(s.transliteration.as_deref(), Some("zoe"));
        assert_eq!(s.pronunciation.as_deref(), Some("dzo-ay'"));
        assert_eq!(s.body, "from 2198; life (literally)");
    }

    #[test]
    fn a_second_form_is_not_repeated_in_the_definition() {
        let entry = |pron: &str, def: &str| {
            let raw = format!("<orth>ἐκ</orth> <pron>{pron}</pron><def>{def}</def></entryFree>");
            source_from_tei(&osis::parse(&raw))
        };
        // (the entry of the module, the pronunciation shown, the definition shown)
        let cases = [
            (
                "{ek} 或 母音前用 ex {ex}",
                "\n or  ex  ex\n\n a preposition",
                "ek, or (before a vowel) ex ex",
                "a preposition",
            ),
            (
                "{akh'-ree} 或 achris {akh'-rece}",
                "or achris akh'-rece; akin to 206",
                "akh'-ree or achris akh'-rece",
                "akin to 206",
            ),
            (
                "{tes'-sar-es} 中性型 tessara {tes'-sar-ah}",
                "tessara tes'-sar-ah a plural number",
                "tes'-sar-es, or neuter tessara tes'-sar-ah",
                "a plural number",
            ),
            (
                "{hoo'-to} 或 (用于母音前 vowel} houtos {hoo'-toce}",
                "houtos hoo'-toce adverb",
                "hoo'-to, or (before a vowel) houtos hoo'-toce",
                "adverb",
            ),
            (
                "{oo} ， 在母音前用 ouk {ook} ; 在有气号之前用ouch {ookh}",
                "ouk ook, and (before an aspirate) ouch ookh a primary word",
                "oo, also (before a vowel) ouk ook, and (before an aspirate) ouch ookh",
                "a primary word",
            ),
            (
                "{hod'-eh} 包括阴性 hede {hay'-deh}",
                "hede hay'-deh, and the neuter tode tod'-e from 3588",
                "hod'-eh, including the feminine hede hay'-deh, and the neuter tode tod'-e",
                "from 3588",
            ),
        ];
        for (pron, def, shown, body) in cases {
            let s = entry(pron, def);
            assert_eq!(s.pronunciation.as_deref(), Some(shown));
            assert_eq!(s.body, body);
        }
        let s = entry(
            "{el-as'-sone} 和 elatton (el-at-tone'}",
            "or elatton el-at-tone' comparative",
        );
        assert_eq!(
            s.pronunciation.as_deref(),
            Some("el-as'-sone or elatton el-at-tone'")
        );
        assert_eq!(s.body, "comparative");
        let s = entry(
            "{hos} 包括阴性的 he {hay}, 和中性的 ho {ho}",
            "he hay, and neuter ho ho probably",
        );
        assert_eq!(
            s.pronunciation.as_deref(),
            Some("hos, including the feminine he hay, and the neuter ho ho")
        );
        assert_eq!(s.body, "probably");
        // an entry without a Chinese note is left as it is
        let s = entry("{a}", "or a thing");
        assert_eq!(s.body, "or a thing");
    }

    #[test]
    fn a_pronunciation_in_the_place_of_the_transliteration_is_moved() {
        let raw = "<orth>πάσχω</orth> <orth type=\"trans\">\"3958 pascho {pas'-kho} 包括 (patho {path'-o} \
                   和 pentho {pen'-tho})</orth><def>patho path'-o, and pentho pen'-tho, used</def></entryFree>";
        let s = source_from_tei(&osis::parse(raw));
        assert_eq!(s.transliteration.as_deref(), Some("pascho"));
        assert_eq!(
            s.pronunciation.as_deref(),
            Some("pas'-kho, including the forms patho path'-o, and pentho pen'-tho")
        );
        assert_eq!(s.body, "used");
    }

    #[test]
    fn plain_entry_header_has_number_transliteration_and_pronunciation() {
        let doc =
            osis::plain_text_document("776  'erets  eh'-rets\n\n from an unused root;\n the earth");
        let s = source_from_plain(&doc);
        assert_eq!(s.headword, None);
        assert_eq!(s.transliteration.as_deref(), Some("'erets"));
        assert_eq!(s.pronunciation.as_deref(), Some("eh'-rets"));
        assert_eq!(s.body, "from an unused root; the earth");
        // a header with single spaces
        let s = source_from_plain(&osis::plain_text_document("12 abc def\n\nbody"));
        assert_eq!(s.transliteration.as_deref(), Some("abc"));
        assert_eq!(s.pronunciation.as_deref(), Some("def"));
        // no header: everything is the body
        let s = source_from_plain(&osis::plain_text_document("just some text\nmore"));
        assert_eq!(s.body, "just some text more");
        assert_eq!(
            source_from_plain(&osis::plain_text_document("")),
            Source::default()
        );
    }
}
