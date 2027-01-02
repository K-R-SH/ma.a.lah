//! STEP's augmented Strong's numbers: which meaning or person a number stands for in a verse.
//!
//! Many numbers cover several (`G2424` is Jesus and Joshua), and STEP gives each a letter. A
//! Bible tags the bare number. As STEP does (`ZVerseBackendDStrong` in its `JSword`), every verse
//! that is read has the letter added to each number, before anything shows or indexes it.
//!
//! `data/augmented-strongs.json.gz`, made by `tools/lexicon/augmented.py` from STEP's table, holds
//! each number's default letter and the verses that use another.

use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use jsword_rs::mapping::map_verse;
use jsword_rs::osis::{Document, Node};
use jsword_rs::reference::VerseKey;
use jsword_rs::versification::{Testament, Versification};
use serde::Deserialize;

use super::strongs::{StrongsLanguage, StrongsNumber};

#[derive(Default, Deserialize)]
struct Letters {
    default: HashMap<String, char>,
    /// `G2424I H834D:-13` by English verse (`Heb.4.8`): the numbers that do not have their default
    /// letter there, with the times in the verse that are meant, or all but those after `-`.
    verses: HashMap<String, String>,
    /// The same by Hebrew verse, where it differs from the English verse of that name.
    #[serde(default)]
    hebrew: HashMap<String, String>,
}

#[derive(Deserialize)]
struct Table {
    ot: Letters,
    nt: Letters,
    /// Greek numbers in the Old Testament.
    lxx: Letters,
}

#[expect(
    clippy::expect_used,
    reason = "the data is built into the app, and the tests read it"
)]
fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut text = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../../data/augmented-strongs.json.gz")[..])
            .read_to_end(&mut text)
            .expect("the data is built by tools/lexicon/augmented.py");
        serde_json::from_slice(&text).expect("the data is built by tools/lexicon/augmented.py")
    })
}

/// Add the letters to the numbers of one verse, read at `ordinal` of a module numbered as `v11n`.
/// A number STEP gives no letters is left as it is, and so is the Deuterocanon.
pub(crate) fn apply(doc: &mut Document, v11n: &'static Versification, ordinal: u32) {
    let (book, chapter, verse) = v11n.decode_ordinal(ordinal);
    if Versification::kjv().book_index(book).is_none() {
        return;
    }
    let mut here = Verse {
        old: v11n.testament(ordinal) == Testament::Old,
        english: english(v11n, book, chapter, verse),
        hebrew: matches!(v11n.name.as_str(), "MT" | "Leningrad")
            .then(|| format!("{book}.{chapter}.{verse}")),
        seen: HashMap::new(),
    };
    here.walk(&mut doc.nodes);
}

/// The verses of the KJV's numbering that a verse of a module is.
fn english(v11n: &'static Versification, book: &str, chapter: u32, verse: u32) -> Vec<String> {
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

/// The verse being read.
struct Verse {
    old: bool,
    english: Vec<String>,
    /// Its Hebrew name, when the module is numbered as the Hebrew Bible is.
    hebrew: Option<String>,
    /// How often each number has come so far.
    seen: HashMap<String, u32>,
}

impl Verse {
    /// Every word in the order of the text, notes too, as STEP counts them.
    fn walk(&mut self, nodes: &mut [Node]) {
        for node in nodes {
            if let Node::Word(word) = node {
                for text in &mut word.strongs {
                    if let Some(lettered) = self.lettered(text) {
                        *text = lettered;
                    }
                }
            }
            self.walk(node.children_mut());
        }
    }

    /// The number as written, with its letter in this verse in place of any it had.
    fn lettered(&mut self, text: &str) -> Option<String> {
        let number = StrongsNumber::parse(text)?;
        let key = number.entry().lexicon_key();
        let time = self.seen.entry(key.clone()).or_insert(0);
        *time += 1;
        let time = *time;
        let table = table();
        let letters = match (number.language, self.old) {
            (StrongsLanguage::Hebrew, _) => &table.ot,
            (StrongsLanguage::Greek, false) => &table.nt,
            (StrongsLanguage::Greek, true) => &table.lxx,
        };
        let letter = self
            .exception(letters, &key, time)
            .or_else(|| letters.default.get(&key).copied())
            // A Greek number the Septuagint's list lacks has the New Testament's default.
            .or_else(|| {
                (number.language == StrongsLanguage::Greek)
                    .then(|| table.nt.default.get(&key).copied())
                    .flatten()
            })?;
        let bare = text.trim_end();
        let bare = match number.suffix {
            Some(_) => bare.strip_suffix(|c: char| c.is_ascii_alphabetic())?,
            None => bare,
        };
        Some(format!("{bare}{letter}"))
    }

    fn exception(&self, letters: &Letters, base: &str, time: u32) -> Option<char> {
        let listed: Vec<&str> = match &self.hebrew {
            Some(verse) => letters
                .hebrew
                .get(verse)
                .or_else(|| letters.verses.get(verse))
                .map(String::as_str)
                .into_iter()
                .collect(),
            None => self
                .english
                .iter()
                .filter_map(|v| letters.verses.get(v).map(String::as_str))
                .collect(),
        };
        listed
            .iter()
            .flat_map(|v| v.split_whitespace())
            .find_map(|token| letter_of(token, base, time))
    }
}

/// The letter a token (`H834D:-13`) gives the `time`th `base` of its verse, if it speaks of it.
fn letter_of(token: &str, base: &str, time: u32) -> Option<char> {
    let (number, times) = match token.split_once(':') {
        Some((number, times)) => (number, Some(times)),
        None => (token, None),
    };
    let mut rest = number.strip_prefix(base)?.chars();
    let letter = rest.next().filter(char::is_ascii_alphabetic)?;
    if rest.next().is_some() {
        return None;
    }
    let meant = match times {
        None => true,
        Some(times) => {
            let (not, places) = times
                .strip_prefix('-')
                .map_or((false, times), |p| (true, p));
            places.chars().any(|c| c.to_digit(10) == Some(time)) != not
        }
    };
    meant.then_some(letter)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers of a verse of made-up text, after its letters are added.
    fn read(v11n: &str, book: &str, chapter: u32, verse: u32, numbers: &[&str]) -> Vec<String> {
        let v11n = Versification::by_name(v11n).unwrap();
        let mut text = String::new();
        for n in numbers {
            text.push_str("<w lemma=\"strong:");
            text.push_str(n);
            text.push_str("\">x</w> ");
        }
        let mut doc = jsword_rs::osis::parse(&text);
        apply(&mut doc, v11n, v11n.ordinal(book, chapter, verse));
        doc.nodes
            .iter()
            .filter_map(|n| match n {
                Node::Word(w) => Some(w.strongs.join(" ")),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_listed_verse_has_its_own_letter_and_the_others_the_default() {
        assert_eq!(read("KJV", "Heb", 4, 8, &["G2424"]), ["G2424I"]);
        assert_eq!(read("KJV", "John", 3, 16, &["G2424"]), ["G2424G"]);
    }

    #[test]
    fn the_padding_is_kept_and_an_own_letter_is_replaced() {
        assert_eq!(
            read("KJV", "Heb", 4, 8, &["G02424", "G2424a"]),
            ["G02424I", "G2424I"]
        );
    }

    #[test]
    fn a_number_without_letters_is_left_alone() {
        assert_eq!(
            read("KJV", "John", 3, 16, &["G3588", "H0"]),
            ["G3588", "H0"]
        );
    }

    #[test]
    fn the_deuterocanon_is_left_alone() {
        assert_eq!(read("Catholic", "Tob", 1, 1, &["H430"]), ["H430"]);
    }

    #[test]
    fn times_in_a_verse_are_told_apart() {
        assert_eq!(letter_of("H834D", "H834", 3), Some('D'));
        assert_eq!(letter_of("H834D:2", "H834", 1), None);
        assert_eq!(letter_of("H834D:2", "H834", 2), Some('D'));
        assert_eq!(letter_of("H834D:-13", "H834", 2), Some('D'));
        assert_eq!(letter_of("H834D:-13", "H834", 3), None);
        assert_eq!(letter_of("H8341D", "H834", 1), None);
    }

    #[test]
    fn hebrew_numbering_is_looked_up_as_hebrew() {
        let (verse, token) = table()
            .ot
            .hebrew
            .iter()
            .find(|(_, v)| !v.is_empty() && !v.contains(':'))
            .unwrap();
        let mut parts = verse.split('.');
        let (book, chapter, number) = (
            parts.next().unwrap(),
            parts.next().unwrap().parse().unwrap(),
            parts.next().unwrap().parse().unwrap(),
        );
        let token = token.split(' ').next().unwrap();
        let bare = token.trim_end_matches(char::is_alphabetic);
        let bare = if bare.len() < 2 { token } else { bare };
        assert_eq!(read("MT", book, chapter, number, &[bare]), [token]);
    }

    /// What STEP's Java makes of the same numbers (`tools/golden/AugmentDump.java`). Set
    /// `AUGMENT_GOLDEN` to the dump of every verse to check them all.
    #[test]
    fn the_letters_are_those_steps_java_gives() {
        let recorded = std::env::var("AUGMENT_GOLDEN").map_or_else(
            |_| include_str!("../../tests/golden/augmented.tsv").to_owned(),
            |path| std::fs::read_to_string(path).unwrap(),
        );
        let mut different = Vec::new();
        let mut checked = 0;
        for line in recorded.lines() {
            let fields: Vec<&str> = line.split('\t').collect();
            let [v11n, verse, _, given, want] = fields[..] else {
                panic!("{line}");
            };
            let mut parts = verse.split('.');
            let (book, chapter, number) = (
                parts.next().unwrap(),
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
            );
            let given: Vec<&str> = given.split(' ').collect();
            let got = read(v11n, book, chapter, number, &given).join(" ");
            if got != want {
                different.push(format!("{v11n} {verse}\n step {want}\n ours {got}"));
            }
            checked += 1;
        }
        assert!(checked > 0);
        assert!(
            different.is_empty(),
            "{} of {checked} differ:\n{}",
            different.len(),
            different
                .iter()
                .take(40)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}
