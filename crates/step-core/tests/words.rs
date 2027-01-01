//! The Word search's suggestions over the built-in word list, and their verse counts.

#![allow(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::time::{Duration, Instant};

use step_core::search::Search;
use step_core::{
    Dirs, IndexState, Match, Scope, SearchMode, SearchQuery, SortOrder, StepCore, WordGroupKind,
    WordLanguage, WordRow, WordSuggestions,
};

use WordGroupKind::{Greek, Hebrew, Names};

fn words(text: &str, language: WordLanguage) -> WordSuggestions {
    step_core::study::words::matching_words(text, language, 10)
}

fn group(found: &WordSuggestions, kind: WordGroupKind) -> &[WordRow] {
    found
        .groups
        .iter()
        .find(|g| g.kind == kind)
        .map_or(&[], |g| &g.rows)
}

fn numbers(rows: &[WordRow]) -> Vec<&str> {
    rows.iter().map(|r| r.forms[0].number.as_str()).collect()
}

#[test]
fn a_transliteration_finds_words_and_places() {
    let found = words("tov", WordLanguage::Hebrew);
    let hebrew = numbers(group(&found, Hebrew));
    assert!(hebrew.starts_with(&["H2896", "H2895"]), "{hebrew:?}");
    assert!(numbers(group(&found, Names)).contains(&"H2897"));
    let good = &group(&found, Hebrew)[0];
    assert!(good.exact);
    assert_eq!(good.forms[0].gloss, "pleasant");
    assert!(good.forms.iter().any(|f| f.reason == "in Aramaic"));
    assert_eq!(group(&found, Greek), []);
}

#[test]
fn spelling_is_loose() {
    for typed in [
        "hesed",
        "chesed",
        "CHE.SED",
        "חסד",
        "חֶסֶד",
        "h2617",
        "H02617",
    ] {
        let found = words(typed, WordLanguage::Hebrew);
        assert!(numbers(group(&found, Hebrew)).contains(&"H2617"), "{typed}");
    }
    for typed in ["agape", "agapē", "αγαπη", "ἀγάπη", "g26"] {
        let found = words(typed, WordLanguage::Greek);
        assert_eq!(numbers(group(&found, Greek))[0], "G26", "{typed}");
    }
}

#[test]
fn a_meaning_finds_both_languages() {
    let found = words("love", WordLanguage::English);
    assert!(numbers(group(&found, Greek)).contains(&"G26"));
    assert!(numbers(group(&found, Hebrew)).contains(&"H160"));
    assert!(found.more);
    let loving = words("loving", WordLanguage::English);
    assert!(numbers(group(&loving, Greek)).contains(&"G26"));
}

#[test]
fn a_name_in_two_languages_is_one_row() {
    let found = words("david", WordLanguage::English);
    let davids: Vec<_> = group(&found, Names)
        .iter()
        .filter(|r| r.forms[0].gloss == "David")
        .collect();
    assert_eq!(davids.len(), 1);
    let numbers: Vec<_> = davids[0].forms.iter().map(|f| &*f.number).collect();
    assert!(numbers.contains(&"H1732") && numbers.contains(&"G1138"));
}

#[test]
fn too_little_or_nothing_typed_finds_nothing() {
    for (typed, language) in [
        ("", WordLanguage::English),
        ("a", WordLanguage::English),
        ("t", WordLanguage::Hebrew),
        ("qqqq", WordLanguage::Greek),
        ("αγαπη", WordLanguage::Hebrew),
    ] {
        assert_eq!(
            words(typed, language),
            WordSuggestions::default(),
            "{typed}"
        );
    }
}

/// A keystroke must not be held up. The first call unpacks the list.
#[test]
fn a_keystroke_is_quick() {
    words("love", WordLanguage::English);
    for (typed, language) in [
        ("lo", WordLanguage::English),
        ("shaschashashas", WordLanguage::Hebrew),
        ("phoooooooooooooo", WordLanguage::Greek),
        ("sh", WordLanguage::Hebrew),
    ] {
        let start = Instant::now();
        words(typed, language);
        let took = start.elapsed();
        assert!(took < Duration::from_secs(1), "{typed}: {took:?}");
    }
}

fn ready(search: &Search, module: &str) {
    search.ensure_index(module, true).unwrap();
    let start = Instant::now();
    while search.index_status(module).unwrap().state != IndexState::Ready {
        assert!(start.elapsed() < Duration::from_secs(120), "no index");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn counts_are_verses_and_any_form_is_enough() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    common::copy_modules(&data.join("modules"), &["OSHB"]);
    let core = StepCore::open(Dirs {
        data,
        config: dir.path().join("config"),
        bundled: None,
    })
    .unwrap();
    ready(&core.search, "OSHB");
    let found = core
        .search
        .suggest_words(&core.library, "tov", WordLanguage::Hebrew, "OSHB", 10)
        .unwrap();
    let row = &group(&found, Hebrew)[0];
    let numbers: Vec<_> = row.forms.iter().map(|f| f.number.clone()).collect();

    let count = |text: &str, matching| {
        let query = SearchQuery {
            modules: vec!["OSHB".to_owned()],
            mode: SearchMode::Strongs,
            text: text.to_owned(),
            scope: Scope::All,
            sort: SortOrder::Bible,
            forms: false,
            matching,
        };
        core.search
            .search(&core.library, &query, 0, 1)
            .unwrap()
            .total
    };
    let any = count(&numbers.join(" "), Match::Any);
    assert!(any > 0);
    assert_eq!(row.verses, Some(any));
    assert!(count("H2896 H2895", Match::Any) > count("H2896 H2895", Match::All));

    let good = core
        .search
        .word(&core.library, "H02896", None, "OSHB")
        .unwrap()
        .unwrap();
    assert_eq!(good.word.forms[0].verses, Some(count("H2896", Match::Any)));
    let joshua = core
        .search
        .word(&core.library, "G2424", Some("Joshua"), "OSHB")
        .unwrap()
        .unwrap();
    assert_eq!(joshua.word.forms[0].gloss, "Joshua");
    assert!(joshua.word.shared);
    assert!(good.related.iter().any(|r| r.number == "H2895"));
    assert_eq!(
        core.search
            .word(&core.library, "H99999", None, "OSHB")
            .unwrap(),
        None
    );
}

fn rows(text: &str, language: WordLanguage) -> Vec<WordRow> {
    words(text, language)
        .groups
        .into_iter()
        .flat_map(|g| g.rows)
        .collect()
}

fn finds(text: &str, language: WordLanguage, number: &str) -> bool {
    rows(text, language)
        .iter()
        .any(|r| r.forms.iter().any(|f| f.number == number))
}

#[test]
fn each_spelling_of_a_word_is_found() {
    for (typed, number) in [
        ("arsēn", "G730"),
        ("helkō", "G1670"),
        ("magadan", "G3093"),
        ("Βηθανία", "G962"),
    ] {
        assert!(finds(typed, WordLanguage::Greek, number), "{typed}");
    }
}

#[test]
fn two_names_with_one_number_are_both_listed() {
    let found = rows("G2266", WordLanguage::Greek);
    let glosses: Vec<_> = found.iter().map(|r| &*r.forms[0].gloss).collect();
    assert_eq!(glosses, ["Herodias", "[Salome]"]);
}

#[test]
fn a_word_copied_from_a_bible_is_found() {
    assert!(finds("בֵּית־לֶחֶם", WordLanguage::Hebrew, "H1035"));
    assert!(finds("ἀγάπη,", WordLanguage::Greek, "G26"));
}

#[test]
fn a_long_transliteration_is_exact() {
    let first = rows("ye.ho.vah sham.mah", WordLanguage::Hebrew).remove(0);
    assert_eq!((&*first.forms[0].number, first.exact), ("H3074", true));
}

#[test]
fn a_meaning_keeps_its_own_punctuation() {
    for (typed, number) in [
        ("Red [Sea]", "H5488"),
        ("El [Elohe]", "H410"),
        ("Come, Lord!", "G3134"),
    ] {
        let found = rows(typed, WordLanguage::English);
        assert!(
            found
                .iter()
                .any(|r| r.exact && r.forms[0].number == number && r.forms[0].gloss == typed),
            "{typed}"
        );
    }
}

#[test]
fn a_word_copied_with_its_signs_is_found() {
    for (copied, clean, language) in [
        ("⸀Καῦδα", "Καῦδα", WordLanguage::Greek),
        ("אֱמֹ֣ר׀", "אֱמֹ֣ר", WordLanguage::Hebrew),
        ("הוּא־", "הוּא", WordLanguage::Hebrew),
    ] {
        assert!(!rows(clean, language).is_empty(), "{clean}");
        assert_eq!(rows(copied, language), rows(clean, language), "{copied}");
    }
}
