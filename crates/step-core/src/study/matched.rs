//! Morphology for a Bible that gives none, taken from the Hebrew and Greek texts (issue #116).
//!
//! `data/matched-morphology.json.gz`, made by `tools/morphology/matched.py` from STEPBible-Data's
//! TAHOT and TAGNT, holds for each verse (KJV numbering) and Strong's number the one morphology
//! code every word with that number has there, and the one extended number. A word of a listed
//! Bible that has no code of its own is given them. Where the words of the Hebrew or Greek text
//! differ, nothing is given: no code is ever chosen between two.

use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use jsword_rs::mapping::map_verse;
use jsword_rs::reference::VerseKey;
use jsword_rs::versification::Versification;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::strongs::{StrongsLanguage, StrongsNumber};
use crate::view::{Block, Inline};

/// The Bibles whose words may be given a code, by module id. Each has had its numbers checked
/// against the Hebrew and Greek; a Bible with wrong numbers would be shown confident, wrong grammar.
const BSB: &str = "BSB";
/// Only in the Old Testament: its New Testament words have codes of their own.
const KJV: &str = "KJV";

/// What the Hebrew or Greek text says of one number of a word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Matched {
    /// The word's own number, as it is in the word's list.
    pub strongs: String,
    /// Its code, as a module writes one (`robinson:V-AAI-3S`, `oshm:HVqp3ms`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub code: Option<String>,
    /// STEP's extended number (`G2424I`), which says which sense or person the word is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sense: Option<String>,
}

#[derive(Deserialize)]
struct Table {
    codes: Vec<String>,
    /// `H430G=12 H776=`: each number with its letter, if one, and the code's place in `codes`.
    verses: HashMap<String, String>,
}

#[expect(
    clippy::expect_used,
    reason = "the data is built into the app, and the tests read it"
)]
fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut text = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../../data/matched-morphology.json.gz")[..])
            .read_to_end(&mut text)
            .expect("the data is built by tools/morphology/matched.py");
        serde_json::from_slice(&text).expect("the data is built by tools/morphology/matched.py")
    })
}

/// The code and extended number of `number` in one verse of the table (`Gen.1.1`).
fn found(table: &Table, verse: &str, number: StrongsNumber) -> (Option<String>, Option<String>) {
    let Some(entries) = table.verses.get(verse) else {
        return (None, None);
    };
    let key = number.entry().lexicon_key();
    for entry in entries.split(' ') {
        let Some((extended, code)) = entry.split_once('=') else {
            continue;
        };
        if StrongsNumber::parse(extended).map(|n| n.entry().lexicon_key()) != Some(key.clone()) {
            continue;
        }
        let scheme = match number.language {
            StrongsLanguage::Greek => "robinson",
            StrongsLanguage::Hebrew => "oshm",
        };
        let code = code
            .parse::<usize>()
            .ok()
            .and_then(|i| table.codes.get(i))
            .map(|c| format!("{scheme}:{c}"));
        let sense = (extended != key).then(|| extended.to_owned());
        return (code, sense);
    }
    (None, None)
}

/// What all the KJV verses that one verse of a Bible maps to say of a number.
fn agreed(verses: &[String], number: StrongsNumber) -> (Option<String>, Option<String>) {
    let table = table();
    let mut all = verses.iter().map(|v| found(table, v, number));
    let Some(mut first) = all.next() else {
        return (None, None);
    };
    for (code, sense) in all {
        if code != first.0 {
            first.0 = None;
        }
        if sense != first.1 {
            first.1 = None;
        }
    }
    first
}

/// The verse as the table names it, mapped into the KJV's numbering.
fn kjv_verses(v11n: &'static Versification, ordinal: u32) -> Vec<String> {
    let (book, chapter, verse) = v11n.decode_ordinal(ordinal);
    let name = |book: &str, chapter: u32, verse: u32| format!("{book}.{chapter}.{verse}");
    let kjv = Versification::kjv();
    if v11n.name == kjv.name {
        return vec![name(book, chapter, verse)];
    }
    let Ok(mapped) = VerseKey::new(v11n, book, chapter, verse).and_then(|key| map_verse(&key, kjv))
    else {
        return Vec::new();
    };
    mapped
        .verses()
        .map(|k| name(k.book(), k.chapter(), k.verse()))
        .collect()
}

/// The KJV verses of the title of the chapter whose first verse is next in `blocks`: the table
/// files a psalm's title under verse 0. Empty when the heading does not stand before verse 1.
fn title_verses(
    v11n: &'static Versification,
    blocks: &[Block],
    ordinal_of: &dyn Fn(u32) -> Option<u32>,
) -> Vec<String> {
    let next = blocks
        .iter()
        .flat_map(|block| match block {
            Block::Paragraph { children } => children.iter().collect(),
            Block::Lines { lines } => lines.iter().flat_map(|l| &l.children).collect::<Vec<_>>(),
            Block::Heading { .. } => Vec::new(),
        })
        .find_map(|inline| match inline {
            Inline::Verse { number } => Some(*number),
            _ => None,
        });
    let Some(first) = next.filter(|&n| n == 1).and_then(ordinal_of) else {
        return Vec::new();
    };
    let (book, chapter, _) = v11n.decode_ordinal(first);
    kjv_verses(v11n, v11n.ordinal(book, chapter, 0))
}

/// What [`apply`] gives a word without a code of its own, for one number of one verse of the
/// module. `in_title` is for a word of a psalm's title, which the module keeps with verse 1.
pub(crate) fn of(
    module: &str,
    v11n: &'static Versification,
    ordinal: u32,
    number: StrongsNumber,
    in_title: bool,
) -> Option<Matched> {
    if (module != BSB && module != KJV)
        || (module == KJV && number.language == StrongsLanguage::Greek)
    {
        return None;
    }
    let ordinal = if in_title {
        let (book, chapter, verse) = v11n.decode_ordinal(ordinal);
        (verse == 1).then(|| v11n.ordinal(book, chapter, 0))?
    } else {
        ordinal
    };
    let (code, sense) = agreed(&kjv_verses(v11n, ordinal), number);
    (code.is_some() || sense.is_some()).then(|| Matched {
        strongs: number.to_string(),
        code,
        sense,
    })
}

/// Give the words of a listed Bible the codes of the Hebrew or Greek text. `ordinal_of` says which
/// verse of the module a verse number in the blocks is. A heading is left alone unless it is part
/// of the text, as a psalm's title is: that has the codes of the title, not of the verse after it.
pub(crate) fn apply(
    module: &str,
    v11n: &'static Versification,
    blocks: &mut [Block],
    ordinal_of: &dyn Fn(u32) -> Option<u32>,
) {
    if module != BSB && module != KJV {
        return;
    }
    let mut verse = Vec::new();
    let walk = |inlines: &mut [Inline], verse: &mut Vec<String>| {
        for inline in inlines {
            walk_one(module, v11n, inline, verse, ordinal_of);
        }
    };
    for i in 0..blocks.len() {
        let title = match blocks.get(i..) {
            Some(
                [Block::Heading {
                    canonical: true, ..
                }, after @ ..],
            ) => title_verses(v11n, after, ordinal_of),
            _ => Vec::new(),
        };
        let Some(block) = blocks.get_mut(i) else {
            continue;
        };
        match block {
            Block::Paragraph { children } => walk(children, &mut verse),
            Block::Lines { lines } => {
                for line in lines {
                    walk(&mut line.children, &mut verse);
                }
            }
            Block::Heading { children, .. } => {
                if !title.is_empty() {
                    walk(children, &mut title.clone());
                }
            }
        }
    }
}

fn walk_one(
    module: &str,
    v11n: &'static Versification,
    inline: &mut Inline,
    verse: &mut Vec<String>,
    ordinal_of: &dyn Fn(u32) -> Option<u32>,
) {
    match inline {
        Inline::Verse { number } => {
            *verse = ordinal_of(*number).map_or_else(Vec::new, |o| kjv_verses(v11n, o));
        }
        Inline::Word {
            strongs,
            morph,
            matched,
            grammar,
            ..
        } if morph.is_empty() => {
            for text in strongs.iter() {
                let Some(number) = StrongsNumber::parse(text) else {
                    continue;
                };
                if module == KJV && number.language == StrongsLanguage::Greek {
                    continue;
                }
                let (code, sense) = agreed(verse, number);
                if let Some(code) = &code {
                    if !morph.contains(code) {
                        morph.push(code.clone());
                    }
                }
                if code.is_some() || sense.is_some() {
                    matched.push(Matched {
                        strongs: text.clone(),
                        code,
                        sense,
                    });
                }
            }
            *grammar = crate::study::grammar::of(morph);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(text: &str) -> StrongsNumber {
        StrongsNumber::parse(text).unwrap()
    }

    fn one(verse: &str, text: &str) -> (Option<String>, Option<String>) {
        agreed(&[verse.to_owned()], number(text))
    }

    #[test]
    fn one_code_is_given() {
        let (code, _) = one("John.3.16", "G25");
        assert_eq!(code.as_deref(), Some("robinson:V-AAI-3S"));
        let (code, sense) = one("Gen.1.1", "H430");
        assert_eq!(code.as_deref(), Some("oshm:HNcmpa"));
        assert_eq!(sense.as_deref(), Some("H430G"));
    }

    #[test]
    fn a_listed_word_is_matched_as_in_the_chapter() {
        let v11n = Versification::kjv();
        let heb = v11n.ordinal("Heb", 4, 8);
        let joshua = of(BSB, v11n, heb, number("G2424"), false).unwrap();
        assert_eq!(joshua.strongs, "G2424");
        assert_eq!(joshua.sense.as_deref(), Some("G2424I"));
        assert_eq!(of(KJV, v11n, heb, number("G2424"), false), None);
        assert_eq!(of("ASV", v11n, heb, number("G2424"), false), None);
    }

    #[test]
    fn differing_codes_give_nothing() {
        // the article stands several times in John 3:16, in several cases
        assert_eq!(one("John.3.16", "G3588").0, None);
        assert_eq!(one("John.3.16", "G9999"), (None, None));
        assert_eq!(one("Nope.1.1", "G25"), (None, None));
    }

    #[test]
    fn the_extended_number_tells_joshua_from_jesus() {
        assert_eq!(one("Acts.7.45", "G2424").1.as_deref(), Some("G2424I"));
    }

    #[test]
    fn a_kethiv_row_with_an_empty_part_still_counts() {
        // "she said" and "you say" are both H559 in Ruth 3:5, with different codes
        assert_eq!(one("Ruth.3.5", "H559").0, None);
        assert_eq!(one("Ruth.3.17", "H559").0, None);
    }

    #[test]
    fn a_psalm_title_has_its_own_codes_and_other_headings_none() {
        let v11n = Versification::kjv();
        let word = || Inline::Word {
            strongs: vec!["H4210".to_owned()],
            lemma: Vec::new(),
            morph: Vec::new(),
            matched: Vec::new(),
            grammar: None,
            children: Vec::new(),
        };
        let heading = |canonical| Block::Heading {
            level: None,
            kind: None,
            canonical,
            children: vec![word()],
        };
        let mut blocks = vec![
            heading(false),
            heading(true),
            Block::Paragraph {
                children: vec![Inline::Verse { number: 1 }],
            },
        ];
        apply(BSB, v11n, &mut blocks, &|verse| {
            Some(v11n.ordinal("Ps", 3, verse))
        });
        let codes = |block: &Block| match block {
            Block::Heading { children, .. } => match children.first() {
                Some(Inline::Word { morph, .. }) => morph.clone(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        assert_eq!(codes(&blocks[0]), Vec::<String>::new());
        assert_eq!(codes(&blocks[1]), ["oshm:HNcmsa"]);
    }

    #[test]
    fn every_code_has_an_explanation() {
        let tmp = tempfile::tempdir().unwrap();
        let settings = std::sync::Arc::new(crate::SettingsStore::open(tmp.path()).unwrap());
        let library = crate::Library::new(tmp.path().join("none"), None, settings);
        let table = table();
        let mut greek = std::collections::BTreeSet::new();
        let mut hebrew = std::collections::BTreeSet::new();
        for entries in table.verses.values() {
            for entry in entries.split(' ') {
                let (extended, code) = entry.split_once('=').unwrap();
                let Ok(i) = code.parse::<usize>() else {
                    continue;
                };
                match number(extended).language {
                    StrongsLanguage::Greek => greek.insert(format!("robinson:{}", table.codes[i])),
                    StrongsLanguage::Hebrew => hebrew.insert(format!("oshm:{}", table.codes[i])),
                };
            }
        }
        for codes in [greek, hebrew] {
            let codes: Vec<String> = codes.into_iter().collect();
            let unknown: Vec<_> = library
                .expand_morphology(&codes)
                .into_iter()
                .filter_map(|m| match m {
                    crate::Morphology::Unknown { code, .. } => Some(code),
                    crate::Morphology::Expanded { .. } => None,
                })
                .collect();
            assert!(unknown.is_empty(), "{} unknown: {unknown:?}", unknown.len());
        }
    }
}
