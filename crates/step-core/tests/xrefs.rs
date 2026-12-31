//! Cross-references: the passage tables, TSK's entry and the preview of a passage.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test stops at the first thing that is wrong"
)]

mod common;

use step_core::study::PassageTable;
use step_core::view::Inline;
use step_core::{Dirs, Library, StepCore};

fn library_with(ids: &[&str]) -> (tempfile::TempDir, Library) {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("data");
    common::copy_modules(&data.join("modules"), ids);
    let core = StepCore::open(Dirs {
        config: tmp.path().join("config"),
        data,
        bundled: None,
    })
    .unwrap();
    (tmp, core.library)
}

fn references(entry: &[Inline]) -> Vec<(String, String)> {
    entry
        .iter()
        .filter_map(|p| match p {
            Inline::Reference { target, children } => {
                let Some(Inline::Text { text, .. }) = children.first() else {
                    return None;
                };
                Some((text.clone(), target.clone().unwrap_or_default()))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_verse_has_the_treasury_entry_and_the_tables() {
    let (_tmp, lib) = library_with(&["ASV", "TSK"]);
    let found = lib.cross_references("ASV", "Gen", 1, 2).unwrap();
    assert!(found.installed);
    let refs = references(&found.entry);
    assert!(
        refs.contains(&("Job 26:7".into(), "Job.26.7".into())),
        "{refs:?}"
    );
    assert!(found.entry.contains(&Inline::Break), "{:?}", found.entry);

    // One reference of the entry names three verses of Isaiah, and is one button.
    assert!(refs.iter().any(|r| r.0 == "Isaiah 40:12-14"), "{refs:?}");

    let quoted = lib.cross_references("ASV", "Gen", 2, 24).unwrap();
    assert!(
        quoted
            .groups
            .iter()
            .any(|g| g.table == PassageTable::UsedInNew),
        "{:?}",
        quoted.groups
    );
}

#[test]
fn a_reference_comes_with_the_start_of_its_first_verse() {
    let (_tmp, lib) = library_with(&["ASV", "TSK"]);
    let found = lib.cross_references("ASV", "Gen", 1, 1).unwrap();
    let words = &found.first_words["John.1.1-John.1.3"];
    assert!(
        words.starts_with("In the beginning was the Word"),
        "{words}"
    );
    // The test Bible has no Isaiah, so a reference there has the label alone.
    assert!(
        !found.first_words.keys().any(|t| t.starts_with("Isa.")),
        "{:?}",
        found.first_words
    );
}

#[test]
fn without_the_treasury_the_tables_are_still_shown() {
    let (_tmp, lib) = library_with(&["ASV"]);
    let found = lib.cross_references("ASV", "Gen", 2, 24).unwrap();
    assert!(!found.installed);
    assert_eq!(found.entry, []);
    assert_ne!(found.groups, []);
}

#[test]
fn a_passage_is_quoted_for_its_preview() {
    let (_tmp, lib) = library_with(&["ASV", "TSK"]);
    let text = lib.passage_text("ASV", "Gen.1.3").unwrap();
    assert_eq!(text.label, "Genesis 1:3");
    assert_eq!(text.module, "ASV");
    assert_eq!(text.place.book, "Gen");
    assert_eq!(text.place.verse, Some(3));
    assert!(!text.more);
    assert!(
        text.verses[0].text.contains("Let there be light"),
        "{:?}",
        text.verses
    );

    let long = lib.passage_text("ASV", "Gen.1.1-Gen.1.31").unwrap();
    assert_eq!(long.verses.len(), 10);
    assert!(long.more);
}

#[test]
fn a_passage_no_bible_has_is_said_to_be_missing() {
    let (_tmp, lib) = library_with(&["ASV"]);
    let error = lib.passage_text("ASV", "nowhere").unwrap_err();
    assert_eq!(error.code, step_core::ErrorCode::InvalidReference);
}
