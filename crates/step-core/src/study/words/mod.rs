//! The word list of the Word search: STEP's Hebrew and Greek words and names, found by meaning,
//! original script, Strong's number or loose transliteration. `tools/lexicon/words.py` makes the
//! data file from STEP's lexicon files.

mod translit;

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use super::lexicon::related_numbers;
use crate::search::stem::Stemming;
use crate::search::tokens::tokens;

/// Punctuation that stands beside a word in a Bible.
const BESIDE: [char; 14] = [
    ',', '.', ';', ':', '!', '?', '(', ')', '[', ']', '“', '”', '·', '׃',
];

/// The longest text looked up.
const LONGEST: usize = 64;

/// What the words are typed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum WordLanguage {
    English,
    Hebrew,
    Greek,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum WordGroupKind {
    Hebrew,
    Greek,
    /// People and places, in either language.
    Names,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WordSuggestions {
    pub groups: Vec<WordGroup>,
    /// A group has more rows than were asked for.
    pub more: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WordGroup {
    pub kind: WordGroupKind,
    pub rows: Vec<WordRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WordRow {
    /// The word itself first, then STEP's other words for it: each can be searched or left out.
    pub forms: Vec<WordForm>,
    /// STEP's kind of word: `word`, `verb`, `man`, `place` and so on.
    pub word_type: String,
    /// The meanings of its other senses.
    pub senses: Vec<String>,
    /// Another name has the same number, so a tagged Bible cannot tell them apart.
    pub shared: bool,
    /// What was typed is the whole gloss, word, number or transliteration.
    pub exact: bool,
    /// How many verses of the chosen Bible have one of the forms, where its index can say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub verses: Option<u32>,
}

/// One word with what a search of it shows above the verses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WordDetail {
    pub word: WordRow,
    /// STEP's related words, without its stop words.
    pub related: Vec<RelatedWord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct RelatedWord {
    pub number: String,
    pub gloss: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WordForm {
    /// `H2896`.
    pub number: String,
    pub original: String,
    pub transliteration: String,
    pub gloss: String,
    /// STEP's reason for listing the form: `named`, `in Greek` and so on. Empty for the word
    /// itself.
    pub reason: String,
    /// How many verses of the chosen Bible have this form, where its index can say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub verses: Option<u32>,
}

/// One line of the data file, with what matching reads from it.
struct Entry {
    number: &'static str,
    word_type: &'static str,
    original: &'static str,
    transliteration: &'static str,
    gloss: &'static str,
    senses: &'static str,
    frequency: u32,
    forms: &'static str,
    /// Lower case.
    meaning: String,
    /// The words of the gloss, the other senses and the English words, lower case.
    words: Vec<String>,
    stems: HashSet<String>,
    /// The original words without points or accents.
    scripts: Vec<String>,
    /// The transliterations without marks.
    spellings: Vec<String>,
    shared: bool,
}

impl Entry {
    fn greek(&self) -> bool {
        self.number.starts_with('G')
    }

    fn name(&self) -> bool {
        !matches!(
            self.word_type,
            "" | "word"
                | "verb"
                | "letter"
                | "title"
                | "month"
                | "festival"
                | "language"
                | "constellation"
                | "creature"
                | "object"
        )
    }
}

/// Lower case without points, accents, apostrophes and editors' signs (U+2E00 to U+2E3B, as
/// STEP), one form of sigma, and a space where a maqaf joins two words.
fn plain(text: &str) -> String {
    text.to_lowercase()
        .nfd()
        .filter(|&c| {
            !is_combining_mark(c)
                && !matches!(c, '\'' | '‘' | '’' | 'ʼ' | 'ʻ' | '\u{2e00}'..='\u{2e3b}')
        })
        .map(|c| match c {
            'ς' => 'σ',
            '־' => ' ',
            _ => c,
        })
        .collect()
}

fn original_script(text: &str) -> bool {
    text.chars()
        .any(|c| matches!(c, '\u{0370}'..='\u{03ff}' | '\u{1f00}'..='\u{1fff}' | '\u{0590}'..='\u{05ff}'))
}

fn transliteration_key(text: &str, greek: bool) -> String {
    let text = text.to_lowercase().replace(['.', '-', 'ʼ', 'ʻ'], "");
    plain(&translit::unmarked(&text, greek))
}

fn words_of(text: &str) -> impl Iterator<Item = &str> {
    tokens(text)
        .into_iter()
        .filter_map(|w| text.get(w.start..w.end))
}

fn read(line: &'static str, stemming: Option<&Stemming>) -> Option<Entry> {
    let mut cells = line.split('\t');
    let mut cell = || cells.next();
    let number = cell()?;
    let word_type = cell()?;
    let original = cell()?;
    let transliteration = cell()?;
    let strongs_transliteration = cell()?;
    let gloss = cell()?;
    let senses = cell()?;
    let english = cell()?;
    let frequency = cell()?.parse().ok()?;
    let forms = cell()?;
    let greek = number.starts_with('G');
    let words: Vec<String> = [gloss, senses, english]
        .iter()
        .flat_map(|t| words_of(t))
        .map(str::to_lowercase)
        .collect();
    // A word may have several spellings, with commas between: each is found by itself.
    let mut spellings: Vec<String> = [transliteration, strongs_transliteration]
        .iter()
        .flat_map(|t| t.split(','))
        .map(|t| transliteration_key(t.trim(), greek))
        .collect();
    spellings.dedup();
    spellings.retain(|s| !s.is_empty());
    Some(Entry {
        number,
        word_type,
        original,
        transliteration,
        gloss,
        senses,
        frequency,
        forms,
        meaning: gloss.to_lowercase(),
        stems: stemming
            .map(|s| words.iter().map(|w| s.stem(w)).collect())
            .unwrap_or_default(),
        words,
        scripts: original.split(',').map(|o| plain(o.trim())).collect(),
        spellings,
        shared: false,
    })
}

/// Unpacked the first time a word is looked up.
#[expect(
    clippy::expect_used,
    reason = "the file is part of the build, and the tests read every line"
)]
fn entries() -> &'static [Entry] {
    static TEXT: OnceLock<String> = OnceLock::new();
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let text = TEXT.get_or_init(|| {
            let mut text = String::new();
            flate2::read::GzDecoder::new(&include_bytes!("../../../data/words.tsv.gz")[..])
                .read_to_string(&mut text)
                .expect("the data is built by tools/lexicon/words.py");
            text
        });
        let stemming = Stemming::for_language("en");
        let mut entries: Vec<Entry> = text
            .lines()
            .map(|line| read(line, stemming.as_ref()).expect("ten cells a line"))
            .collect();
        let mut held: HashMap<&str, usize> = HashMap::new();
        for entry in &entries {
            *held.entry(entry.number).or_default() += 1;
        }
        for entry in &mut entries {
            entry.shared = held.get(entry.number).is_some_and(|&n| n > 1);
        }
        entries
    })
}

/// How closely a word matches: the lower, the closer.
type Closeness = u8;

/// What was typed, ready to be compared.
enum Typed {
    /// Each word as typed and as stemmed.
    Meaning(String, Vec<(String, String)>),
    Script(String),
    /// A number without leading zeros, as `H28`.
    Number(String),
    Sound(Vec<String>),
}

impl Typed {
    fn read(text: &str, language: WordLanguage) -> Option<Typed> {
        // A word copied from a Bible may bring the punctuation beside it. A meaning is left as it
        // is: some have brackets or a comma of their own.
        let text = if language == WordLanguage::English {
            text.trim()
        } else {
            text.trim_matches(|c: char| c.is_whitespace() || BESIDE.contains(&c))
        }
        .to_lowercase();
        let length = text.chars().count();
        if length == 0 || length > LONGEST {
            return None;
        }
        if language == WordLanguage::English {
            let stemming = Stemming::for_language("en")?;
            let words: Vec<_> = words_of(&text)
                .map(|w| (w.to_owned(), stemming.stem(w)))
                .collect();
            return (length >= 2 && !words.is_empty()).then_some(Typed::Meaning(text, words));
        }
        if original_script(&text) {
            // A maqaf or a paseq may be left at either end.
            let word = plain(&text);
            let word = word.trim_matches(|c: char| !c.is_alphanumeric());
            return (!word.is_empty()).then(|| Typed::Script(word.to_owned()));
        }
        let greek = language == WordLanguage::Greek;
        let letter = if greek { 'g' } else { 'h' };
        if let Some(digits) = text.strip_prefix(letter) {
            if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
                let letter = letter.to_ascii_uppercase();
                return Some(Typed::Number(format!(
                    "{letter}{}",
                    digits.trim_start_matches('0')
                )));
            }
        }
        if length < 2 {
            return None;
        }
        let typed = text.replace(['.', '-', '\'', '‘', '’', 'ʼ', 'ʻ'], "");
        let mut spellings: Vec<String> = translit::spellings(&typed, greek)
            .iter()
            .map(|s| plain(s))
            .filter(|s| !s.is_empty())
            .collect();
        spellings.sort();
        spellings.dedup();
        (!spellings.is_empty()).then_some(Typed::Sound(spellings))
    }

    fn matches(&self, entry: &Entry) -> Option<Closeness> {
        match self {
            Typed::Meaning(text, words) => {
                if entry.meaning == *text {
                    return Some(0);
                }
                let mut closeness = 1;
                for (word, stem) in words {
                    if entry.words.contains(word) || entry.stems.contains(stem) {
                        continue;
                    }
                    if !entry.words.iter().any(|w| w.starts_with(word)) {
                        return None;
                    }
                    closeness = 2;
                }
                Some(closeness)
            }
            Typed::Script(text) => closest(&entry.scripts, |w| w == text, |w| w.starts_with(text)),
            Typed::Number(number) => {
                if entry.number == number {
                    Some(0)
                } else {
                    entry.number.starts_with(number).then_some(2)
                }
            }
            Typed::Sound(spellings) => closest(
                &entry.spellings,
                |w| spellings.iter().any(|s| s == w),
                |w| spellings.iter().any(|s| w.starts_with(s.as_str())),
            ),
        }
    }
}

fn closest(
    words: &[String],
    exact: impl Fn(&str) -> bool,
    prefix: impl Fn(&str) -> bool,
) -> Option<Closeness> {
    if words.iter().any(|w| exact(w)) {
        Some(0)
    } else {
        words.iter().any(|w| prefix(w)).then_some(2)
    }
}

fn row(entry: &Entry) -> WordRow {
    let own = WordForm {
        number: entry.number.to_owned(),
        original: entry.original.to_owned(),
        transliteration: entry.transliteration.to_owned(),
        gloss: entry.gloss.to_owned(),
        reason: String::new(),
        verses: None,
    };
    let others = entry.forms.split(';').filter_map(|form| {
        let mut cells = form.split('~');
        let mut cell = || cells.next().map(str::to_owned);
        let (number, reason, gloss) = (cell()?, cell()?, cell()?);
        Some(WordForm {
            number,
            reason,
            gloss,
            original: cell()?,
            transliteration: cell()?,
            verses: None,
        })
    });
    WordRow {
        forms: std::iter::once(own).chain(others).collect(),
        word_type: entry.word_type.to_owned(),
        senses: entry
            .senses
            .split('|')
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect(),
        shared: entry.shared,
        exact: false,
        verses: None,
    }
}

/// The most frequent word of a number.
fn chief(number: &str) -> Option<&'static Entry> {
    entries()
        .iter()
        .filter(|e| e.number == number)
        .max_by_key(|e| e.frequency)
}

/// The row of one number, as a search that names it shows it. `gloss` picks among the names that
/// share a number; without it, or when none has it, the most frequent is given.
#[must_use]
pub fn word(number: &str, gloss: Option<&str>) -> Option<WordDetail> {
    let first = chief(number)?;
    let named = gloss.and_then(|g| {
        entries()
            .iter()
            .find(|e| e.number == number && e.gloss == g)
    });
    let related = related_numbers(number)
        .iter()
        .filter_map(|n| chief(n))
        .map(|e| RelatedWord {
            number: e.number.to_owned(),
            gloss: e.gloss.to_owned(),
        })
        .collect();
    Some(WordDetail {
        word: row(named.unwrap_or(first)),
        related,
    })
}

/// The words that match, in groups: exact matches first, then the most frequent. At most `limit`
/// rows a group. The verse counts are left out.
#[must_use]
pub fn matching_words(text: &str, language: WordLanguage, limit: u32) -> WordSuggestions {
    let Some(typed) = Typed::read(text, language) else {
        return WordSuggestions::default();
    };
    let mut found: Vec<(Closeness, &Entry)> = entries()
        .iter()
        .filter(|e| match language {
            WordLanguage::English => true,
            WordLanguage::Hebrew => !e.greek(),
            WordLanguage::Greek => e.greek(),
        })
        .filter_map(|e| Some((typed.matches(e)?, e)))
        .collect();
    found.sort_by_key(|&(closeness, e)| (closeness, std::cmp::Reverse(e.frequency)));

    let mut suggestions = WordSuggestions::default();
    for kind in [
        WordGroupKind::Hebrew,
        WordGroupKind::Greek,
        WordGroupKind::Names,
    ] {
        // A name in both languages is listed by STEP under each number: keep the first. Two names
        // with one number stay two rows.
        let mut listed: HashMap<Vec<String>, String> = HashMap::new();
        let mut rows = found
            .iter()
            .filter(|(_, e)| match kind {
                WordGroupKind::Hebrew => !e.name() && !e.greek(),
                WordGroupKind::Greek => !e.name() && e.greek(),
                WordGroupKind::Names => e.name(),
            })
            .map(|&(closeness, e)| WordRow {
                exact: closeness == 0,
                ..row(e)
            })
            .filter(|r| {
                if kind != WordGroupKind::Names {
                    return true;
                }
                let mut numbers: Vec<_> = r.forms.iter().map(|f| f.number.clone()).collect();
                let own = numbers.first().cloned().unwrap_or_default();
                numbers.sort();
                *listed.entry(numbers).or_insert_with(|| own.clone()) == own
            });
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let group: Vec<WordRow> = rows.by_ref().take(limit).collect();
        suggestions.more |= rows.next().is_some();
        if !group.is_empty() {
            suggestions.groups.push(WordGroup { kind, rows: group });
        }
    }
    suggestions
}
