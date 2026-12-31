//! STEP's three passage tables: Old Testament passages used in the New Testament, Old Testament
//! parallels and the Harmony of the Gospels. `tools/passages/build.py` makes the data file; it
//! needs no module. The tables are in KJV numbering.

use std::sync::OnceLock;

use jsword_rs::mapping::{map_passage, map_verse};
use jsword_rs::passage::Passage;
use jsword_rs::reference::VerseKey;
use jsword_rs::versification::Versification;
use jsword_rs::Result;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Which table a row is from, in the order rows are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PassageTable {
    /// The verse is in the New Testament and uses the passages listed.
    UsedHere,
    /// The verse is in the Old Testament and the passages listed use it.
    UsedInNew,
    OldTestamentParallel,
    GospelHarmony,
}

/// One row of a table that names a verse, seen from that verse.
#[derive(Debug, Clone, PartialEq)]
pub struct RelatedPassages {
    pub table: PassageTable,
    /// The name of the event or list; quotations have none.
    pub title: Option<String>,
    /// The row's other passages, in the verse's numbering. One in a book that numbering does not
    /// have, as Matthew for a Hebrew Bible, stays in KJV numbering:
    /// [`Passage::versification`] says which.
    pub passages: Vec<Passage>,
}

#[derive(Deserialize)]
struct File {
    /// New Testament passage, then Old Testament passage.
    quotations: Vec<(String, String)>,
    /// A title, then the passages.
    parallels: Vec<Vec<String>>,
    harmony: Vec<Vec<String>>,
}

struct Row {
    table: PassageTable,
    title: Option<String>,
    passages: Vec<Passage>,
}

fn rows() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| parse(include_str!("../../data/passage-tables.json")))
}

#[expect(
    clippy::expect_used,
    reason = "the file is part of the build, and the tests read every row"
)]
fn parse(json: &str) -> Vec<Row> {
    let file: File = serde_json::from_str(json).expect("the passage tables are valid");
    let quotations = file.quotations.into_iter().map(|(new, old)| Row {
        table: PassageTable::UsedHere,
        title: None,
        passages: vec![passage(&new), passage(&old)],
    });
    let titled = |table: PassageTable| {
        move |cells: Vec<String>| {
            let mut cells = cells.into_iter();
            Row {
                table,
                title: cells.next(),
                passages: cells.map(|c| passage(&c)).collect(),
            }
        }
    };
    quotations
        .chain(
            file.parallels
                .into_iter()
                .map(titled(PassageTable::OldTestamentParallel)),
        )
        .chain(
            file.harmony
                .into_iter()
                .map(titled(PassageTable::GospelHarmony)),
        )
        .collect()
}

/// Ranges such as `Gen.10.2-10.29`, separated by spaces; a verse of `$` ends its chapter.
#[expect(
    clippy::expect_used,
    reason = "the file is part of the build, and the tests read every row"
)]
fn passage(text: &str) -> Passage {
    let kjv = Versification::kjv();
    let mut out = Passage::empty(kjv);
    for range in text.split(' ') {
        let (start, end) = match range.split_once('-') {
            Some((start, end)) => (start, Some(end)),
            None => (range, None),
        };
        let mut parts = start.split('.');
        let book = parts.next().expect("a book");
        let number = |s: Option<&str>| -> u32 { s.and_then(|s| s.parse().ok()).expect("a number") };
        let chapter = number(parts.next());
        let verse = number(parts.next());
        let (end_chapter, end_verse) = match end.and_then(|e| e.split_once('.')) {
            Some((c, "$")) => {
                let c = number(Some(c));
                (c, kjv.last_verse(book, c))
            }
            Some((c, v)) => (number(Some(c)), number(Some(v))),
            None => (chapter, verse),
        };
        for (c, v) in [(chapter, verse), (end_chapter, end_verse)] {
            assert!(kjv.is_valid(book, c, v), "no such verse: {range}");
        }
        let (from, to) = (
            kjv.ordinal(book, chapter, verse),
            kjv.ordinal(book, end_chapter, end_verse),
        );
        assert!(from <= to, "a range that runs backwards: {range}");
        out.add_range(from, to);
    }
    out
}

/// The ranges of a passage that do not hold the verse.
fn without(passage: &Passage, holds: impl Fn(&Passage) -> bool) -> Passage {
    let v11n = passage.versification();
    let mut out = Passage::empty(v11n);
    for &(from, to) in passage.ranges() {
        let mut range = Passage::empty(v11n);
        range.add_range(from, to);
        if !holds(&range) {
            out.add_range(from, to);
        }
    }
    out
}

/// The rows that name a verse, looked up from either side.
pub fn related_passages(key: &VerseKey) -> Result<Vec<RelatedPassages>> {
    let v11n = key.versification();
    let asked = map_verse(key, Versification::kjv())?;
    let holds = |p: &Passage| {
        asked
            .ranges()
            .iter()
            .any(|&(s, e)| p.ranges().iter().any(|&(from, to)| s <= to && from <= e))
    };

    let mut found: Vec<RelatedPassages> = Vec::new();
    for row in rows() {
        let Some(at) = row.passages.iter().position(holds) else {
            continue;
        };
        // A quotation's Old Testament passage is its second one.
        let table = match row.table {
            PassageTable::UsedHere if at == 1 => PassageTable::UsedInNew,
            table => table,
        };
        let mut passages = Vec::new();
        for cell in &row.passages {
            let other = match table {
                // Of a quotation, only the other side: the rest of the verse's own side does
                // not use it.
                PassageTable::UsedHere | PassageTable::UsedInNew if holds(cell) => continue,
                PassageTable::UsedHere | PassageTable::UsedInNew => cell.clone(),
                // Elsewhere one cell can hold two accounts, such as Luke and Acts.
                PassageTable::OldTestamentParallel | PassageTable::GospelHarmony => {
                    without(cell, holds)
                }
            };
            if other.is_empty() {
                continue;
            }
            if other.verses().any(|v| v11n.contains_book(v.book())) {
                let mapped = map_passage(&other, v11n)?;
                if !mapped.is_empty() {
                    passages.push(mapped);
                }
            } else {
                passages.push(other);
            }
        }
        let related = RelatedPassages {
            table,
            title: row.title.clone(),
            passages,
        };
        if !related.passages.is_empty() && !found.contains(&related) {
            found.push(related);
        }
    }
    found.sort_by_key(|r| r.table);
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(v11n: &str, reference: &str) -> Vec<(PassageTable, Option<String>, Vec<String>)> {
        let v11n = Versification::by_name(v11n).expect("known");
        let key = VerseKey::parse(v11n, reference).expect("a verse");
        related_passages(&key)
            .expect("looked up")
            .into_iter()
            .map(|r| {
                let refs = r.passages.iter().map(Passage::osis_ref).collect();
                (r.table, r.title, refs)
            })
            .collect()
    }

    #[test]
    fn every_row_of_the_file_reads() {
        let count = |table| rows().iter().filter(|r| r.table == table).count();
        assert_eq!(count(PassageTable::UsedHere), 471);
        assert_eq!(count(PassageTable::OldTestamentParallel), 146);
        assert_eq!(count(PassageTable::GospelHarmony), 174);
    }

    #[test]
    fn a_quotation_is_found_from_either_side() {
        let new = look("KJV", "Matt.1.23");
        assert!(new.contains(&(PassageTable::UsedHere, None, vec!["Isa.7.14".into()])));
        let old = look("KJV", "Isa.7.14");
        assert!(old.contains(&(PassageTable::UsedInNew, None, vec!["Matt.1.23".into()])));
    }

    #[test]
    fn the_harmony_names_the_event_and_the_other_gospels() {
        let found = look("KJV", "Mark.1.10");
        assert_eq!(
            found,
            [(
                PassageTable::GospelHarmony,
                Some("Baptism of Jesus".into()),
                vec![
                    "Matt.3.13-Matt.3.17".into(),
                    "Luke.3.21-Luke.3.22".into(),
                    "John.1.29-John.1.34".into()
                ]
            )]
        );
    }

    #[test]
    fn passages_are_in_the_numbering_of_the_verse() {
        // KJV Ps.51.1 is Vulg Ps.50.3.
        let kjv = look("KJV", "Rom.3.4");
        let vulg = look("Vulg", "Rom.3.4");
        let refs = |rows: &[(PassageTable, Option<String>, Vec<String>)]| {
            rows.iter().flat_map(|r| r.2.clone()).collect::<Vec<_>>()
        };
        assert!(refs(&kjv).iter().any(|r| r.contains("Ps.51.4")), "{kjv:?}");
        assert!(
            refs(&vulg).iter().any(|r| r.contains("Ps.50.6")),
            "{vulg:?}"
        );
    }

    #[test]
    fn a_cell_with_two_accounts_lists_the_one_without_the_verse() {
        let lists = |verse: &str, passage: &str| {
            let found = look("KJV", verse);
            assert!(
                found.iter().any(|r| r.2.iter().any(|p| p == passage)),
                "{verse}: {found:?}"
            );
        };
        lists("Acts.1.9", "Luke.24.50-Luke.24.53");
        lists("Luke.24.51", "Acts.1.3-Acts.1.11");
        lists("Jer.39.4", "Jer.52.4-Jer.52.11");
        lists("Isa.37.1", "2Chr.32.20");
    }

    #[test]
    fn a_hebrew_bible_keeps_new_testament_passages_in_kjv_numbering() {
        let v11n = Versification::by_name("MT").expect("known");
        let key = VerseKey::parse(v11n, "Isa.7.14").expect("a verse");
        let rows = related_passages(&key).expect("looked up");
        let used = rows
            .iter()
            .find(|r| r.table == PassageTable::UsedInNew)
            .expect("Matthew quotes it");
        assert_eq!(used.passages[0].osis_ref(), "Matt.1.23");
        assert_eq!(used.passages[0].versification().name, "KJV");
    }

    #[test]
    fn a_verse_no_table_names_has_no_rows() {
        assert_eq!(look("KJV", "3John.1.1"), []);
    }
}
