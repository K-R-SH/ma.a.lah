//! Parallel reading on the fixture modules: ASV and `FxEnglish` (KJV numbering), OSHB (Hebrew
//! numbering, right to left), `SynLzss` (plain text, which the app cannot show yet).

#![allow(
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::collections::BTreeSet;
use std::sync::Arc;

use common::*;
use step_core::{Cell, Direction, ErrorCode, Library, ParallelChapter, Place, SettingsStore};

struct Env {
    tmp: tempfile::TempDir,
    lib: Library,
}

fn env(ids: &[&str]) -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data/modules");
    copy_modules(&root, ids);
    let settings = Arc::new(SettingsStore::open(&tmp.path().join("config")).unwrap());
    let lib = Library::new(root, None, settings);
    Env { tmp, lib }
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

/// The verse numbers a pane shows, over all rows.
fn shown(p: &ParallelChapter, pane: usize) -> BTreeSet<u32> {
    p.rows
        .iter()
        .filter_map(|r| match &r.cells[pane] {
            Cell::Text { verses, .. } => Some(verses.iter().copied()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn verses_of(c: &Cell) -> Vec<u32> {
    match c {
        Cell::Text { verses, .. } => verses.clone(),
        _ => Vec::new(),
    }
}

#[test]
fn versions_with_the_same_numbering_line_up_one_verse_to_a_row() {
    let e = env(&["ASV", "FxEnglish"]);
    let p = e
        .lib
        .parallel(&ids(&["ASV", "FxEnglish"]), "John", 3, false)
        .unwrap();
    assert_eq!(p.title, "John 3");
    assert_eq!(p.panes.len(), 2);
    // FxEnglish has a section heading in front of verse 1, which gets a row of its own.
    assert_eq!(p.rows.len(), 37);
    assert_eq!(p.rows[0].label, "");
    assert_eq!(p.rows[0].cells[0], Cell::Empty);
    assert_eq!(verses_of(&p.rows[0].cells[1]), vec![0]);
    for (i, row) in p.rows[1..].iter().enumerate() {
        let n = i as u32 + 1;
        assert_eq!(row.label, n.to_string());
        for cell in &row.cells {
            match cell {
                Cell::Text { verses, span, .. } => {
                    assert_eq!((verses.as_slice(), *span), (&[n][..], 1));
                }
                other => panic!("row {n}: {other:?}"),
            }
        }
    }
}

#[test]
fn the_neighbours_are_those_of_the_first_version() {
    let e = env(&["ASV", "FxEnglish"]);
    let p = e
        .lib
        .parallel(&ids(&["ASV", "FxEnglish"]), "John", 3, false)
        .unwrap();
    assert_eq!(p.previous, Some(Place::chapter("John", 2)));
    assert_eq!(p.next, Some(Place::chapter("John", 4)));
}

#[test]
fn a_hebrew_verse_that_holds_a_title_and_a_verse_spans_both_rows() {
    // KJV numbers the psalm title apart from verse 1; Hebrew numbering has one verse for both.
    let e = env(&["ASV", "OSHB", "FxEnglish"]);
    let p = e
        .lib
        .parallel(&ids(&["ASV", "OSHB", "FxEnglish"]), "Ps", 23, false)
        .unwrap();
    let labels: Vec<&str> = p.rows.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(labels, vec!["", "1", "2", "3", "4", "5", "6"]);
    // The Hebrew cell starts on the heading row and covers verse 1's row too.
    match &p.rows[0].cells[1] {
        Cell::Text { verses, span, .. } => assert_eq!((verses.as_slice(), *span), (&[1][..], 2)),
        other => panic!("{other:?}"),
    }
    assert_eq!(p.rows[1].cells[1], Cell::Covered);
    // The rest line up, and the other English version keeps its own title row.
    assert_eq!(verses_of(&p.rows[2].cells[1]), vec![2]);
    assert_eq!(verses_of(&p.rows[0].cells[2]), vec![0]);
    assert_eq!(p.rows[0].cells[0], Cell::Empty);
}

#[test]
fn a_hebrew_verse_is_split_into_two_when_the_other_version_has_two() {
    // The same chapter with the Hebrew Bible as the base: its first verse is the title and
    // verse 1 of the English one.
    let e = env(&["ASV", "OSHB"]);
    let p = e
        .lib
        .parallel(&ids(&["OSHB", "ASV"]), "Ps", 23, false)
        .unwrap();
    // The Hebrew chapter heading has no text, but it maps to the English title, so the English
    // cell that holds the title and verse 1 spans the heading row and verse 1's row.
    assert_eq!(p.rows[0].label, "");
    assert_eq!(p.rows[0].cells[0], Cell::Empty);
    match &p.rows[0].cells[1] {
        Cell::Text { verses, span, .. } => assert_eq!((verses.as_slice(), *span), (&[0, 1][..], 2)),
        other => panic!("{other:?}"),
    }
    assert_eq!(verses_of(&p.rows[1].cells[0]), vec![1]);
    assert_eq!(p.rows[1].cells[1], Cell::Covered);
    assert_eq!(verses_of(&p.rows[2].cells[1]), vec![2]);
    assert_eq!(p.rows.len(), 7);
}

#[test]
fn each_pane_has_the_direction_and_language_of_its_version() {
    let e = env(&["ASV", "OSHB"]);
    let p = e
        .lib
        .parallel(&ids(&["ASV", "OSHB"]), "Ps", 23, false)
        .unwrap();
    assert_eq!(
        (p.panes[0].direction, p.panes[0].language.as_str()),
        (Direction::Ltr, "en")
    );
    assert_eq!(
        (p.panes[1].direction, p.panes[1].language.as_str()),
        (Direction::Rtl, "hbo")
    );
    assert!(p.panes[0].description.contains("American"));
}

#[test]
fn a_verse_that_moves_to_another_chapter_stays_beside_its_partner() {
    // Malachi 4 in English numbering is the end of Malachi 3 in Hebrew numbering.
    let e = env(&["ASV", "OSHB"]);
    let p = e
        .lib
        .parallel(&ids(&["ASV", "OSHB"]), "Mal", 4, false)
        .unwrap();
    assert_eq!(p.rows.len(), 6);
    for (i, row) in p.rows.iter().enumerate() {
        assert_eq!(verses_of(&row.cells[0]), vec![i as u32 + 1]);
        assert_eq!(verses_of(&row.cells[1]), vec![i as u32 + 19]);
    }
    // The first 18 verses of the Hebrew chapter belong to Malachi 3 and are not shown here.
    assert_eq!(shown(&p, 1), (19..=24).collect());
}

#[test]
fn no_verse_of_a_version_is_left_out() {
    let e = env(&["ASV", "OSHB", "FxEnglish"]);
    for (modules, book, chapter) in [
        (&["ASV", "OSHB", "FxEnglish"][..], "Ps", 23),
        (&["OSHB", "ASV", "FxEnglish"][..], "Ps", 23),
        (&["ASV", "FxEnglish"][..], "John", 3),
        (&["FxEnglish", "ASV"][..], "Gen", 1),
    ] {
        let p = e.lib.parallel(&ids(modules), book, chapter, false).unwrap();
        for (pane, id) in modules.iter().enumerate() {
            let own = e.lib.chapter(id, book, chapter).unwrap();
            let mut expected = BTreeSet::new();
            for b in &own.blocks {
                collect_verses(b, &mut expected);
            }
            if own.empty {
                continue;
            }
            let got = shown(&p, pane);
            for v in &expected {
                assert!(
                    got.contains(v),
                    "{id} {book} {chapter}: verse {v} is not shown"
                );
            }
        }
    }
}

fn collect_verses(b: &step_core::Block, out: &mut BTreeSet<u32>) {
    use step_core::{Block, Inline};
    let mut push = |inl: &[Inline]| {
        for i in inl {
            if let Inline::Verse { number } = i {
                out.insert(*number);
            }
        }
    };
    match b {
        Block::Paragraph { children } => push(children),
        Block::Lines { lines } => lines.iter().for_each(|l| push(&l.children)),
        Block::Heading { .. } => {}
    }
}

#[test]
fn a_version_without_the_book_says_so_and_the_others_still_show() {
    let e = env(&["ASV", "OSHB", "FxEnglish"]);
    let p = e
        .lib
        .parallel(&ids(&["ASV", "OSHB", "FxEnglish"]), "John", 3, false)
        .unwrap();
    let problem = p.panes[1].problem.as_deref().unwrap();
    assert!(problem.contains("John"), "{problem}");
    assert!(p.panes[0].problem.is_none() && p.panes[2].problem.is_none());
    assert_eq!(p.rows.len(), 37);
    assert!(p.rows.iter().all(|r| r.cells[1] == Cell::Empty));
    assert_eq!(verses_of(&p.rows[16].cells[2]), vec![16]);
}

#[test]
fn a_version_that_cannot_be_read_gets_a_pane_that_says_why() {
    let e = env(&["ASV", "SynLzss"]);
    // GBF has no parser yet, so a module that declares it cannot be read.
    let conf = e.tmp.path().join("data/modules/mods.d/synlzss.conf");
    let text = std::fs::read_to_string(&conf).unwrap();
    std::fs::write(&conf, format!("{text}\nSourceType=GBF\n")).unwrap();
    let p = e
        .lib
        .parallel(&ids(&["ASV", "SynLzss"]), "Gen", 1, false)
        .unwrap();
    assert!(p.panes[1].problem.as_deref().unwrap().contains("SynLzss"));
    assert!(shown(&p, 0).contains(&1));
}

#[test]
fn a_version_with_no_text_for_the_chapter_is_marked_empty() {
    let e = env(&["ASV", "FxEnglish"]);
    // FxEnglish has Genesis 1 but ASV has John 1 and FxEnglish does not.
    let p = e
        .lib
        .parallel(&ids(&["ASV", "FxEnglish"]), "John", 1, false)
        .unwrap();
    assert!(!p.panes[0].empty);
    assert!(p.panes[1].empty && p.panes[1].problem.is_none());
}

#[test]
fn the_first_version_must_have_the_place_and_the_count_must_be_one_to_six() {
    let all = [
        "ASV",
        "OSHB",
        "FxEnglish",
        "Tisch",
        "SynNRSV",
        "SynLzss",
        "SynRaw",
    ];
    let e = env(&all);
    let err = e
        .lib
        .parallel(&ids(&["OSHB", "ASV"]), "John", 3, false)
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::NoSuchBook);
    let err = e
        .lib
        .parallel(&ids(&["ASV"]), "John", 99, false)
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidReference);
    let err = e.lib.parallel(&[], "John", 3, false).unwrap_err();
    assert_eq!(err.code, ErrorCode::Module);
    let seven = ids(&all);
    assert_eq!(
        e.lib.parallel(&seven, "John", 3, false).unwrap_err().code,
        ErrorCode::Module
    );
    assert_eq!(
        e.lib
            .parallel(&ids(&["Nope"]), "John", 3, false)
            .unwrap_err()
            .code,
        ErrorCode::ModuleNotFound
    );
    // One version is allowed: it is the Reader's chapter in rows.
    assert_eq!(
        e.lib
            .parallel(&ids(&["ASV"]), "John", 3, false)
            .unwrap()
            .rows
            .len(),
        36
    );
}

#[test]
fn the_result_crosses_to_the_ui_as_camel_case_json() {
    let e = env(&["ASV", "OSHB"]);
    let p = e
        .lib
        .parallel(&ids(&["ASV", "OSHB"]), "Ps", 23, false)
        .unwrap();
    let json = serde_json::to_value(&p).unwrap();
    assert_eq!(json["bookName"], "Psalms");
    assert_eq!(json["panes"][1]["direction"], "rtl");
    assert_eq!(json["rows"][0]["cells"][0]["kind"], "empty");
    assert_eq!(json["rows"][0]["cells"][1]["kind"], "text");
    assert_eq!(json["rows"][0]["cells"][1]["span"], 2);
    assert_eq!(json["rows"][1]["cells"][1]["kind"], "covered");
}

/// How many runs a cell marks as added, and words as missing.
fn marked(c: &Cell) -> (usize, usize) {
    let json = serde_json::to_string(c).unwrap();
    (
        json.matches("\"differs\"").count(),
        json.matches("\"removed\"").count(),
    )
}

fn reference(c: &Cell) -> &str {
    match c {
        Cell::Text { reference, .. } => reference,
        _ => "",
    }
}

#[test]
fn each_cell_names_its_verses_in_its_own_numbering() {
    let e = env(&["ASV", "OSHB"]);
    let p = e
        .lib
        .parallel(&ids(&["ASV", "OSHB"]), "Mal", 4, false)
        .unwrap();
    assert_eq!(reference(&p.rows[0].cells[0]), "Malachi 4:1");
    assert_eq!(reference(&p.rows[0].cells[1]), "Malachi 3:19");
    // Each pane says which chapter its verses are in, in its own numbering.
    let chapters = |c: &Cell| match c {
        Cell::Text { book, chapters, .. } => (book.clone(), chapters.clone()),
        _ => (String::new(), Vec::new()),
    };
    assert_eq!(chapters(&p.rows[0].cells[0]), ("Mal".to_owned(), vec![4]));
    assert_eq!(chapters(&p.rows[0].cells[1]), ("Mal".to_owned(), vec![3]));
    // Merged verses: the English title and verse 1 in one cell beside the Hebrew verse 1.
    let p = e
        .lib
        .parallel(&ids(&["OSHB", "ASV"]), "Ps", 23, false)
        .unwrap();
    assert_eq!(reference(&p.rows[0].cells[1]), "Psalms 23:1");
}

#[test]
fn differences_are_marked_in_versions_of_the_same_language_only() {
    let e = env(&["ASV", "OSHB", "FxEnglish"]);
    let modules = ids(&["ASV", "OSHB", "FxEnglish"]);
    let plain = e.lib.parallel(&modules, "John", 3, false).unwrap();
    let p = e.lib.parallel(&modules, "John", 3, true).unwrap();
    let totals = |p: &ParallelChapter, pane: usize| {
        p.rows
            .iter()
            .map(|r| marked(&r.cells[pane]))
            .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
    };
    for pane in 0..3 {
        assert_eq!(totals(&plain, pane), (0, 0));
    }
    assert_eq!(totals(&p, 0), (0, 0), "the first version is not marked");
    assert_eq!(totals(&p, 1), (0, 0), "another language is not compared");
    assert_ne!(totals(&p, 2), (0, 0));
}
