//! Interlinear reading on the fixture modules: ASV (tagged), OSHB (Hebrew numbering, right to
//! left), Tisch (tagged Greek) and the Strong's lexicons.

#![allow(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::sync::Arc;

use common::*;
use step_core::{ErrorCode, Inline, InterlinearChapter, Lexicons, Library, SettingsStore};

fn chapter(ids: &[&str], book: &str, number: u32) -> InterlinearChapter {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data/modules");
    copy_modules(&root, ids);
    copy_modules(&root, &["StrongsGreek", "StrongsHebrew"]);
    let settings = Arc::new(SettingsStore::open(&tmp.path().join("config")).unwrap());
    let lib = Library::new(root, None, settings);
    let modules: Vec<String> = ids.iter().map(|s| (*s).to_owned()).collect();
    lib.interlinear(&modules, book, number, &Lexicons::default())
        .unwrap()
}

fn text(nodes: &[Inline]) -> String {
    nodes
        .iter()
        .map(|n| match n {
            Inline::Text { text, .. } => text.clone(),
            Inline::Word { children, .. } | Inline::Reference { children, .. } => text(children),
            _ => String::new(),
        })
        .collect()
}

#[test]
fn the_first_version_gives_the_columns_and_drops_no_text() {
    let c = chapter(&["ASV"], "John", 1);
    let verse = c.verses.iter().find(|v| v.label == "1").unwrap();
    let line: Vec<String> = verse.columns.iter().map(|c| text(&c.top)).collect();
    let joined = line.join(" ");
    assert!(joined.starts_with("In the beginning"), "{joined}");
    assert!(verse.columns.iter().all(|c| c.under.is_empty()));
    assert!(c.panes[0].word_data);
}

#[test]
fn a_greek_text_gets_its_dictionary_forms_and_matching_words() {
    let c = chapter(&["Tisch", "ASV"], "John", 1);
    let columns = &c.verses.iter().find(|v| v.label == "1").unwrap().columns;
    assert!(columns
        .iter()
        .any(|c| c.original.is_some() && c.transliteration.is_some()));
    assert!(columns.iter().any(|c| !c.under[0].is_empty()));
    assert!(columns.iter().any(|c| !c.grammar.is_empty()));
}

#[test]
fn a_hebrew_psalm_is_matched_across_its_numbering() {
    // Hebrew Psalm 23:1 holds the title, which the ASV numbers apart from verse 1.
    let c = chapter(&["OSHB", "ASV"], "Ps", 23);
    assert_eq!(c.panes[1].pane.problem, None);
    let first = c.verses.iter().find(|v| v.label == "1").unwrap();
    assert!(first.columns.iter().any(|c| !c.under[0].is_empty()));
    // STEP's lexicon is the chosen one, and gives the Hebrew words their sound, which the
    // installed BDB glosses would not.
    assert!(first.columns.iter().any(|c| c.transliteration.is_some()));
}

#[test]
fn a_version_without_text_for_the_chapter_keeps_its_place() {
    let c = chapter(&["ASV", "Tisch"], "Ps", 23);
    assert!(c.panes[1].pane.empty);
    assert!(!c.panes[1].word_data);
    assert!(c
        .verses
        .iter()
        .flat_map(|v| &v.columns)
        .all(|c| c.under == [""]));
}

#[test]
fn no_version_or_too_many_is_an_error() {
    let tmp = tempfile::tempdir().unwrap();
    let settings = Arc::new(SettingsStore::open(tmp.path()).unwrap());
    let lib = Library::new(tmp.path().to_path_buf(), None, settings);
    let err = lib
        .interlinear(&[], "John", 1, &Lexicons::default())
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::Module);
}
