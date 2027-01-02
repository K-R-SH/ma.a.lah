//! The words of a verse and the verses related to it, over the fixture Bibles.

#![allow(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use jsword_rs::module::discover;
use jsword_rs::storage::FsStorage;
use jsword_rs::sword::Module;
use step_core::search::verse_text;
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
fn a_failed_index_build_still_lists_the_words() {
    let tmp = tempfile::tempdir().unwrap();
    let core = open(tmp.path(), &["ASV"]);
    // a file where the indexes' folder belongs
    std::fs::write(tmp.path().join("data/indexes"), "").unwrap();
    core.search.ensure_index("ASV", true).unwrap();
    let start = Instant::now();
    let words = loop {
        let words = core
            .search
            .verse_words(&core.library, "ASV", &verse("John", 3, 16))
            .unwrap();
        if words.failed.is_some() {
            break words;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "no failure");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(words.state, SearchState::Ready);
    assert!(words.words.iter().any(|w| w.number == "G25"));
    assert!(words.words.iter().all(|w| w.in_bible.is_none()));
}

#[test]
fn related_by_vocabulary_matches_twice_and_leaves_the_verse_out() {
    let tmp = tempfile::tempdir().unwrap();
    let core = open(tmp.path(), &["ASV"]);
    ready(&core, "ASV");
    let words = |place: &Place| {
        core.search
            .verse_words(&core.library, "ASV", place)
            .unwrap()
            .words
    };
    // Ps 23:1 has verses that share only one of its numbers, which are not related
    for (book, chapter, number) in [("John", 3, 16), ("Ps", 23, 1)] {
        let at = verse(book, chapter, number);
        let related = core
            .search
            .related_by_vocabulary(&core.library, "ASV", &at)
            .unwrap();
        let found = listed(&related);
        assert!(!found.is_empty() && found.len() <= 50, "{found:?}");
        assert_eq!(related.total as usize, found.len());
        assert!(!related.hits.iter().any(|h| h.key == at));
        assert!(related
            .hits
            .iter()
            .all(|h| h.texts[0].text.iter().any(|m| m.marked)));
        // STEP's rule: two of the verse's less common numbers, or one that it tags twice
        let asked: Vec<_> = words(&at)
            .into_iter()
            .filter(|w| w.in_bible.unwrap() < 200)
            .map(|w| w.number)
            .collect();
        let tagged = tagged_numbers("ASV", &format!("{book}.{chapter}.{number}"));
        for hit in &related.hits {
            let mut shared: Vec<_> = words(&hit.key).into_iter().map(|w| w.number).collect();
            shared.retain(|n| asked.contains(n));
            // the scan reads the module, which has no letters
            let shared: Vec<_> = shared.iter().map(|n| without_letter(n)).collect();
            let matches = tagged.iter().filter(|t| shared.contains(t)).count();
            assert!(matches >= 2, "{:?} {shared:?}", hit.key);
        }
    }
}

fn without_letter(number: &str) -> String {
    number
        .trim_end_matches(|c: char| c.is_ascii_alphabetic())
        .to_owned()
}

/// The numbers of a fixture verse, one for each time a word is tagged with it.
fn tagged_numbers(module: &str, reference: &str) -> Vec<String> {
    let storage = Arc::new(FsStorage::new(common::fixtures()));
    let info = discover(storage.as_ref())
        .unwrap()
        .into_iter()
        .find(|i| i.id() == module)
        .unwrap();
    let m = Module::open(storage, &info).unwrap();
    let v11n = m.versification();
    let mut parts = reference.split('.');
    let (book, chapter, verse) = (
        parts.next().unwrap(),
        parts.next().unwrap().parse().unwrap(),
        parts.next().unwrap().parse().unwrap(),
    );
    let doc = m
        .read_ordinal_doc(v11n.ordinal(book, chapter, verse))
        .unwrap();
    verse_text(&doc)
        .tagged
        .iter()
        .flat_map(|(_, numbers)| numbers.iter().map(|n| n.entry().to_string()))
        .collect()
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
