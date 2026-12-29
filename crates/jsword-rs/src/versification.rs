//! Versification systems: the numbering of books, chapters and verses.
//!
//! The tables come from `data/versifications.json`, written by `tools/golden/V11nDump.java`
//! from Java `JSword`, so every system matches the reference exactly.
//!
//! Ordinals follow `JSword`: ordinal 0 is the Bible introduction, 1 the Old Testament
//! introduction, then each book has a slot for its introduction (chapter 0), and each
//! chapter has a slot for verse 0 (the chapter heading) followed by its verses. The New
//! Testament introduction follows the Old Testament.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

static DATA: &str = include_str!("../data/versifications.json");

#[derive(Debug, Deserialize)]
struct RawFile {
    systems: Vec<RawSystem>,
}

#[derive(Debug, Deserialize)]
struct RawSystem {
    name: String,
    ot: Vec<RawBook>,
    nt: Vec<RawBook>,
    #[serde(rename = "maxOrdinal")]
    max_ordinal: u32,
    #[serde(rename = "otMaxOrdinal")]
    ot_max_ordinal: u32,
}

#[derive(Debug, Deserialize)]
struct RawBook {
    osis: String,
    last: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Testament {
    Old,
    New,
}

/// One book in a versification.
#[derive(Debug, Clone)]
pub struct BookEntry {
    /// OSIS book id, for example `Gen` or `1John`. Introductions are `Intro.Bible`, `Intro.OT`, `Intro.NT`.
    pub osis: String,
    /// Last verse of each chapter. Index 0 is chapter 0 (the book introduction) and holds 0.
    pub last_verse: Vec<u32>,
    /// Ordinal of verse 0 of each chapter (index 0 is the book introduction slot).
    pub chapter_starts: Vec<u32>,
}

/// A numbering system. Obtain one with [`Versification::by_name`].
#[derive(Clone)]
pub struct Versification {
    pub name: String,
    /// All books in order, including the `Intro.*` pseudo books.
    pub books: Vec<BookEntry>,
    ot_max_ordinal: u32,
    nt_max_ordinal: u32,
    index: HashMap<String, usize>,
}

impl std::fmt::Debug for Versification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Versification({})", self.name)
    }
}

impl Versification {
    fn build(raw: &RawSystem) -> Versification {
        fn push(books: &mut Vec<BookEntry>, osis: &str, chapters: &[u32]) {
            let mut last = vec![0u32];
            last.extend_from_slice(chapters);
            books.push(BookEntry {
                osis: osis.to_string(),
                last_verse: last,
                chapter_starts: Vec::new(),
            });
        }
        let mut books: Vec<BookEntry> = Vec::new();
        push(&mut books, "Intro.Bible", &[]);
        if !raw.ot.is_empty() {
            push(&mut books, "Intro.OT", &[]);
            for b in &raw.ot {
                push(&mut books, &b.osis, &b.last);
            }
        }
        let mut nt_intro_index = None;
        if !raw.nt.is_empty() {
            nt_intro_index = Some(books.len());
            push(&mut books, "Intro.NT", &[]);
            for b in &raw.nt {
                push(&mut books, &b.osis, &b.last);
            }
        }
        let mut ordinal = 0u32;
        let mut ot_max = 0u32;
        for (i, b) in books.iter_mut().enumerate() {
            if Some(i) == nt_intro_index {
                ot_max = ordinal - 1;
            }
            for &lv in &b.last_verse {
                b.chapter_starts.push(ordinal);
                ordinal += lv + 1;
            }
        }
        let nt_max = ordinal - 1;
        if raw.nt.is_empty() {
            ot_max = nt_max;
        }
        debug_assert_eq!(nt_max, raw.max_ordinal, "{}: max ordinal", raw.name);
        debug_assert_eq!(ot_max, raw.ot_max_ordinal, "{}: OT max ordinal", raw.name);
        let index = books
            .iter()
            .enumerate()
            .map(|(i, b)| (b.osis.clone(), i))
            .collect();
        Versification {
            name: raw.name.clone(),
            books,
            ot_max_ordinal: ot_max,
            nt_max_ordinal: nt_max,
            index,
        }
    }

    /// Look up a system by its `JSword` name (`KJV`, `MT`, `NRSV`, ...).
    #[must_use]
    pub fn by_name(name: &str) -> Option<&'static Versification> {
        all().iter().find(|v| v.name == name)
    }

    /// The default system, `KJV`.
    ///
    /// # Panics
    ///
    /// Never in a build whose tests pass: `KJV` is part of the data built into the crate.
    #[expect(clippy::expect_used, reason = "built into the crate")]
    #[must_use]
    pub fn kjv() -> &'static Versification {
        Self::by_name("KJV").expect("KJV is built in")
    }

    pub fn names() -> impl Iterator<Item = &'static str> {
        all().iter().map(|v| v.name.as_str())
    }

    #[must_use]
    pub fn max_ordinal(&self) -> u32 {
        self.nt_max_ordinal
    }

    #[must_use]
    pub fn max_ot_ordinal(&self) -> u32 {
        self.ot_max_ordinal
    }

    /// Index of a book in `books`, by OSIS id.
    #[must_use]
    pub fn book_index(&self, osis: &str) -> Option<usize> {
        self.index.get(osis).copied()
    }

    fn book(&self, osis: &str) -> Option<&BookEntry> {
        self.book_index(osis).and_then(|i| self.books.get(i))
    }

    #[must_use]
    pub fn contains_book(&self, osis: &str) -> bool {
        self.index.contains_key(osis)
    }

    /// Number of the last chapter (0 if the book is not in this system).
    #[must_use]
    pub fn last_chapter(&self, osis: &str) -> u32 {
        self.book(osis).map_or(0, |b| {
            u32::try_from(b.last_verse.len().saturating_sub(1)).unwrap_or(u32::MAX)
        })
    }

    /// Last verse of a chapter (0 if the book or chapter does not exist).
    #[must_use]
    pub fn last_verse(&self, osis: &str, chapter: u32) -> u32 {
        self.book(osis)
            .and_then(|b| b.last_verse.get(chapter as usize).copied())
            .unwrap_or(0)
    }

    /// Ordinal of (book, chapter, verse). Out of range gives 0, as `JSword` does for a bad chapter.
    #[must_use]
    pub fn ordinal(&self, osis: &str, chapter: u32, verse: u32) -> u32 {
        self.book(osis)
            .and_then(|b| b.chapter_starts.get(chapter as usize))
            .map_or(0, |s| s + verse)
    }

    #[must_use]
    pub fn testament(&self, ordinal: u32) -> Testament {
        if ordinal > self.ot_max_ordinal {
            Testament::New
        } else {
            Testament::Old
        }
    }

    /// Position inside its testament's index file. New Testament ordinals start at 1: `JSword` keeps
    /// an extra leading record in the New Testament files (testament introduction).
    #[must_use]
    pub fn testament_ordinal(&self, ordinal: u32) -> u32 {
        let nt = self.ot_max_ordinal + 1;
        if ordinal >= nt {
            ordinal - nt + 1
        } else {
            ordinal
        }
    }

    /// Inverse of [`Versification::testament_ordinal`], clamped to the system's range.
    #[must_use]
    pub fn ordinal_from_testament(&self, testament: Testament, testament_ordinal: u32) -> u32 {
        match testament {
            Testament::New => (self.ot_max_ordinal + testament_ordinal).min(self.nt_max_ordinal),
            Testament::Old => testament_ordinal.min(self.ot_max_ordinal),
        }
    }

    /// Count of ordinals in a testament (`None` is both).
    #[must_use]
    pub fn count(&self, testament: Option<Testament>) -> u32 {
        let total = self.nt_max_ordinal + 1;
        match testament {
            None => total,
            Some(Testament::Old) => self.ot_max_ordinal + 1,
            Some(Testament::New) => total - (self.ot_max_ordinal + 1),
        }
    }

    /// Book, chapter and verse of an ordinal (clamped into range, as `JSword` does).
    #[must_use]
    pub fn decode_ordinal(&self, ordinal: u32) -> (&str, u32, u32) {
        let ord = ordinal.min(self.nt_max_ordinal);
        // the book is the last one whose first ordinal is <= ord
        let bi = match self
            .books
            .binary_search_by(|b| b.chapter_starts.first().cmp(&Some(&ord)))
        {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let Some(b) = self.books.get(bi) else {
            return ("", 0, 0);
        };
        let ci = match b.chapter_starts.binary_search(&ord) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let verse = match b.chapter_starts.get(ci) {
            Some(start) if ci > 0 => ord - start,
            _ => 0,
        };
        (&b.osis, u32::try_from(ci).unwrap_or(u32::MAX), verse)
    }

    /// Whether the reference exists in this system.
    #[must_use]
    pub fn is_valid(&self, osis: &str, chapter: u32, verse: u32) -> bool {
        self.book(osis)
            .and_then(|b| b.last_verse.get(chapter as usize))
            .is_some_and(|&last| verse <= last)
    }
}

#[expect(
    clippy::expect_used,
    reason = "the data is built into the crate, and tests read it"
)]
fn all() -> &'static Vec<Versification> {
    static ALL: OnceLock<Vec<Versification>> = OnceLock::new();
    ALL.get_or_init(|| {
        let f: RawFile = serde_json::from_str(DATA).expect("versifications.json is valid");
        f.systems.iter().map(Versification::build).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kjv_has_known_shape() {
        let v = Versification::kjv();
        assert_eq!(v.max_ordinal(), 32359);
        assert_eq!(v.max_ot_ordinal(), 24114);
        assert_eq!(v.last_chapter("Gen"), 50);
        assert_eq!(v.last_verse("Gen", 1), 31);
        assert_eq!(v.last_verse("Ps", 119), 176);
    }

    #[test]
    fn ordinals_round_trip_in_every_system() {
        for name in Versification::names() {
            let v = Versification::by_name(name).unwrap();
            for ord in 0..=v.max_ordinal() {
                let (b, c, vs) = v.decode_ordinal(ord);
                assert_eq!(
                    v.ordinal(b, c, vs),
                    ord,
                    "{name} ordinal {ord} -> {b} {c}:{vs}"
                );
            }
        }
    }

    #[test]
    fn first_ordinals() {
        let v = Versification::kjv();
        assert_eq!(v.decode_ordinal(0), ("Intro.Bible", 0, 0));
        assert_eq!(v.decode_ordinal(1), ("Intro.OT", 0, 0));
        assert_eq!(v.decode_ordinal(2), ("Gen", 0, 0));
        assert_eq!(v.decode_ordinal(3), ("Gen", 1, 0));
        assert_eq!(v.decode_ordinal(4), ("Gen", 1, 1));
    }

    #[test]
    fn testament_split() {
        let v = Versification::kjv();
        let first_nt = v.max_ot_ordinal() + 1;
        assert_eq!(v.testament(first_nt - 1), Testament::Old);
        assert_eq!(v.testament(first_nt), Testament::New);
        assert_eq!(v.testament_ordinal(first_nt), 1);
        assert_eq!(v.decode_ordinal(first_nt), ("Intro.NT", 0, 0));
    }

    #[test]
    fn mt_has_no_new_testament() {
        let v = Versification::by_name("MT").unwrap();
        assert_eq!(v.max_ot_ordinal(), v.max_ordinal());
    }
}
