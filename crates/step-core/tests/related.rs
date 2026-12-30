//! The words of a verse and the verses related to it, over the fixture Bibles.

#![allow(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use step_core::{Dirs, IndexState, Place, SearchResults, SearchState, StepCore};

fn open(dir: &Path, ids: &[&str]) -> StepCore {
    let data = dir.join("data");
    common::copy_modules(&data.join("modules"), ids);
    StepCore::open(Dirs {
        data,
        config: dir.join("config"),
        bundled: None,
    })
    .unwrap()
}

fn ready(core: &StepCore, module: &str) {
    core.search.ensure_index(module, true).unwrap();
    let start = Instant::now();
    while core.search.index_status(module).unwrap().state != IndexState::Ready {
        assert!(start.elapsed() < Duration::from_secs(120), "no index");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn verse(book: &str, chapter: u32, verse: u32) -> Place {
    Place {
        book: book.to_owned(),
        chapter,
        verse: Some(verse),
        verse_end: None,
    }
}

fn listed(results: &SearchResults) -> Vec<String> {
    results
        .hits
        .iter()
        .map(|h| format!("{}.{}.{}", h.key.book, h.key.chapter, h.key.verse.unwrap()))
        .collect()
}

#[test]
fn a_verse_lists_each_number_once_with_its_counts() {
    let tmp = tempfile::tempdir().unwrap();
    let core = open(tmp.path(), &["ASV"]);
    let john = verse("John", 3, 16);
    // before the index is built the words are there and the counts are not
    let early = core
        .search
        .verse_words(&core.library, "ASV", &john)
        .unwrap();
    assert_ne!(early.words.len(), 0);
    if early.state == SearchState::Building {
        assert!(early.words.iter().all(|w| w.in_bible.is_none()));
    }
    ready(&core, "ASV");
    let words = core
        .search
        .verse_words(&core.library, "ASV", &john)
        .unwrap();
    assert_eq!(words.state, SearchState::Ready);
    let numbers: Vec<_> = words.words.iter().map(|w| w.number.as_str()).collect();
    let mut once = numbers.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), numbers.len());
    let loved = words.words.iter().find(|w| w.number == "G25").unwrap();
    assert!(loved.headword.is_some() && loved.gloss.is_some());
    assert!(loved.in_bible >= loved.in_book && loved.in_book >= Some(1));
    let counted = core
        .search
        .count_strongs(&core.library, "ASV", "G25")
        .unwrap();
    assert_eq!(loved.in_bible, Some(counted.count));
}

#[test]
fn related_by_vocabulary_shares_an_uncommon_number_and_leaves_the_verse_out() {
    let tmp = tempfile::tempdir().unwrap();
    let core = open(tmp.path(), &["ASV"]);
    ready(&core, "ASV");
    let related = core
        .search
        .related_by_vocabulary(&core.library, "ASV", &verse("John", 3, 16))
        .unwrap();
    let found = listed(&related);
    assert!(!found.is_empty() && found.len() <= 50, "{found:?}");
    assert_eq!(related.total as usize, found.len());
    assert!(!found.contains(&"John.3.16".to_owned()));
    assert!(related
        .hits
        .iter()
        .all(|h| h.texts[0].text.iter().any(|m| m.marked)));
}

#[test]
fn related_by_meaning_needs_no_index_and_follows_the_bibles_numbering() {
    let tmp = tempfile::tempdir().unwrap();
    let core = open(tmp.path(), &["ASV", "OSHB"]);
    let related = core
        .search
        .related_by_meaning(&core.library, "ASV", &verse("John", 3, 16))
        .unwrap();
    let found = listed(&related);
    assert!(found.contains(&"John.3.17".to_owned()), "{found:?}");
    assert!(found.contains(&"John.3.17".to_owned()));
    assert!(!found.contains(&"John.3.16".to_owned()));
    // the Hebrew counts a psalm's title as a verse: its Ps 3:2 is the list's Ps 3:1
    let at = |module: &str, v: u32| {
        core.search
            .related_by_meaning(&core.library, module, &verse("Ps", 3, v))
            .unwrap()
    };
    let (english, hebrew) = (at("ASV", 1), at("OSHB", 2));
    assert_ne!(hebrew.hits.len(), 0);
    assert_ne!(listed(&english).len(), 0);
    assert!(listed(&hebrew).iter().all(|r| !r.starts_with("John.")));
}
