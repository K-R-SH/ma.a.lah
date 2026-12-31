//! STEP's brief lexicons (TBESG for Greek, TBESH for Hebrew), made by `tools/lexicon/step_lexicon.py`
//! and built into the app. They give each number its senses: a gloss, the word in its own script, a
//! transliteration and, for Greek, STEP's definition. TBESH's Hebrew definitions are not included
//! (see THIRD-PARTY-NOTICES.md), so a Hebrew entry takes its meaning from Strong's.

use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::strongs::{StrongsLanguage, StrongsNumber};
use jsword_rs::reference::VerseKey;
use jsword_rs::versification::Versification;

/// The source id of STEP's own lexicon, where a lexicon module's id goes otherwise.
pub const STEP_LEXICON: &str = "step";
/// The line that names it.
pub const STEP_LEXICON_NAME: &str = "STEP Bible (CC BY 4.0)";

/// A run of a definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Run {
    Text {
        text: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(optional, as = "Option<bool>")]
        bold: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(optional, as = "Option<bool>")]
        italic: bool,
    },
    Break,
    /// `text` as the definition writes it, `target` the first verse it names (`Matt.1.21`).
    Ref {
        target: String,
        text: String,
    },
}

/// One sense of a number: a meaning of a word, or one of the people who share it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Sense {
    /// The extended number, `G2424G`.
    pub number: String,
    pub gloss: String,
    pub headword: String,
    pub transliteration: String,
    /// STEP's short grammar of the word, such as `G:N-F`.
    pub part_of_speech: String,
    /// Empty for Hebrew.
    pub meaning: Vec<Run>,
}

/// A run as the data file writes it.
#[derive(Deserialize)]
#[serde(untagged)]
enum Stored {
    Break(#[expect(dead_code, reason = "the number only marks a line break")] u8),
    Plain(String),
    Styled(String, String),
    Ref(
        #[expect(dead_code, reason = "the kind of run, told apart by its length")] String,
        String,
        String,
    ),
}

impl Stored {
    fn run(&self) -> Run {
        let text = |text: &String, style: &str| Run::Text {
            text: text.clone(),
            bold: style.contains('b'),
            italic: style.contains('i'),
        };
        match self {
            Stored::Break(_) => Run::Break,
            Stored::Plain(t) => text(t, ""),
            Stored::Styled(style, t) => text(t, style),
            // STEP's file names a few verses that do not exist (`Matt.92.6`): they stay text
            Stored::Ref(_, target, t) if !verse_exists(target) => text(t, ""),
            Stored::Ref(_, target, t) => Run::Ref {
                target: target.clone(),
                text: t.clone(),
            },
        }
    }
}

/// Whether the KJV, whose numbering STEP's references are in, has `Matt.1.21`.
fn verse_exists(target: &str) -> bool {
    let mut parts = target.split('.');
    let (Some(book), Some(chapter), Some(verse)) = (
        parts.next(),
        parts.next().and_then(|n| n.parse().ok()),
        parts.next().and_then(|n| n.parse().ok()),
    ) else {
        return false;
    };
    verse > 0 && VerseKey::new(Versification::kjv(), book, chapter, verse).is_ok()
}

#[derive(Deserialize)]
struct StoredSense {
    n: String,
    g: String,
    w: String,
    t: String,
    p: String,
    /// Which definition, when it has one: senses with the same text share it.
    m: Option<usize>,
}

#[derive(Deserialize)]
struct Table {
    numbers: HashMap<String, Vec<StoredSense>>,
    meanings: Vec<Vec<Stored>>,
}

#[expect(
    clippy::expect_used,
    reason = "the data is built into the app, and the tests read both files"
)]
fn unpack(bytes: &[u8]) -> Table {
    let mut text = Vec::new();
    flate2::read::GzDecoder::new(bytes)
        .read_to_end(&mut text)
        .expect("the data is built by tools/lexicon/step_lexicon.py");
    serde_json::from_slice(&text).expect("the data is built by tools/lexicon/step_lexicon.py")
}

/// Unpacked the first time a number of the language is asked for.
fn table(language: StrongsLanguage) -> &'static Table {
    static GREEK: OnceLock<Table> = OnceLock::new();
    static HEBREW: OnceLock<Table> = OnceLock::new();
    match language {
        StrongsLanguage::Greek => {
            GREEK.get_or_init(|| unpack(include_bytes!("../../data/lexicon-greek.json.gz")))
        }
        StrongsLanguage::Hebrew => {
            HEBREW.get_or_init(|| unpack(include_bytes!("../../data/lexicon-hebrew.json.gz")))
        }
    }
}

/// The senses of a number in STEP's order. Empty when STEP's lexicon lacks it.
pub(crate) fn senses(number: StrongsNumber) -> Vec<Sense> {
    let table = table(number.language);
    let Some(senses) = table.numbers.get(&number.lexicon_key()) else {
        return Vec::new();
    };
    senses
        .iter()
        .map(|s| Sense {
            number: extended(&s.n),
            gloss: s.g.clone(),
            headword: s.w.clone(),
            transliteration: s.t.clone(),
            part_of_speech: s.p.clone(),
            meaning: s
                .m
                .and_then(|i| table.meanings.get(i))
                .map(|runs| runs.iter().map(Stored::run).collect())
                .unwrap_or_default(),
        })
        .collect()
}

/// `G0026` as `G26`, and `G2424G` with its letter as STEP writes it: `H2148V` and `H2148v` are
/// two people.
fn extended(written: &str) -> String {
    let Some((letter, rest)) = written.split_at_checked(1) else {
        return written.to_owned();
    };
    format!("{letter}{}", rest.trim_start_matches('0'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hebrew_prefix_has_steps_label() {
        let prefix = StrongsNumber::parse("H9003")
            .map(senses)
            .unwrap_or_default();
        assert_eq!(prefix.first().map(|s| s.gloss.as_str()), Some("in/on/with"));
    }
}
