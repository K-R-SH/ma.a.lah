//! The matching against STEP's own code: `tools/golden/InterlinearDump.java` records, for each
//! verse, what `InterlinearProviderImpl` puts under each tagged word. Only letters and digits are
//! compared, since punctuation before a word is left with the word before it here.

#![allow(
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Arc;

use common::*;
use serde_json::Value;
use sha2::{Digest, Sha256};
use step_core::{Inline, InterlinearChapter, Lexicons, Library, SettingsStore};

fn sha256(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .fold(String::new(), |mut out, b| {
            write!(out, "{b:02x}").unwrap();
            out
        })
}

/// What stands under the tagged words of a verse, and how many there are.
fn under(chapter: &InterlinearChapter, verse: u64) -> (usize, String) {
    let label = verse.to_string();
    let columns = chapter
        .verses
        .iter()
        .filter(|v| v.label == label)
        .flat_map(|v| &v.columns)
        .filter(
            |c| matches!(c.top.first(), Some(Inline::Word { strongs, .. }) if !strongs.is_empty()),
        );
    let mut out = String::new();
    let mut words = 0;
    for column in columns {
        words += 1;
        let text = column.under.first().map_or("", String::as_str);
        // Java's `isLetterOrDigit` leaves out Hebrew points, which Rust counts as alphabetic.
        let point = |c: &char| ('\u{591}'..='\u{5c7}').contains(c);
        out.extend(text.chars().filter(|c| c.is_alphanumeric() && !point(c)));
        out.push('|');
    }
    (words, out)
}

#[test]
fn words_are_matched_as_step_matches_them() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data/modules");
    copy_modules(&root, &["ASV", "OSHB", "Tisch"]);
    let settings = Arc::new(SettingsStore::open(&tmp.path().join("config")).unwrap());
    let lib = Library::new(root, None, settings);

    let mut chapters: BTreeMap<String, InterlinearChapter> = BTreeMap::new();
    let mut wrong = Vec::new();
    let mut checked = 0;
    for line in include_str!("golden/interlinear.jsonl").lines() {
        let g: Value = serde_json::from_str(line).unwrap();
        let text = |k: &str| g[k].as_str().unwrap().to_owned();
        let modules = [text("first"), text("other")];
        let (book, number) = (
            text("book"),
            u32::try_from(g["chapter"].as_u64().unwrap()).unwrap(),
        );
        let chapter = chapters
            .entry(format!("{modules:?} {book} {number}"))
            .or_insert_with(|| {
                lib.interlinear(&modules, &book, number, &Lexicons::default())
                    .unwrap()
            });
        let verse = g["verse"].as_u64().unwrap();
        let (words, under) = under(chapter, verse);
        checked += 1;
        if words as u64 != g["words"].as_u64().unwrap() || sha256(&under) != text("sha256") {
            wrong.push(format!(
                "{}>{} {book} {number}:{verse}: {words} words (STEP {}) {under}",
                modules[0], modules[1], g["words"]
            ));
        }
    }
    assert!(checked > 100, "{checked}");
    assert!(
        wrong.is_empty(),
        "{} of {checked} verses differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
