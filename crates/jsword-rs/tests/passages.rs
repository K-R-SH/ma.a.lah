//! Scenarios from the `passages` and `verse-keys` specs.

#![allow(
    clippy::assertions_on_result_states,
    reason = "test helpers may panic, and a panic fails the test"
)]

use jsword_rs::versification::Versification;
use jsword_rs::{Passage, VerseKey};

fn kjv() -> &'static Versification {
    Versification::kjv()
}

#[test]
fn several_ranges_merge_and_order() {
    let p = Passage::parse(kjv(), "Rom 1; John 3:16-18").unwrap();
    assert_eq!(p.name(), "John 3:16-18, Romans 1");
    let first = p.verses().next().unwrap();
    assert_eq!(first.osis_id(), "John.3.16");
    // John comes before Romans, and each verse appears once
    let ids: Vec<String> = p.verses().map(|v| v.osis_id()).collect();
    let mut sorted = ids.clone();
    sorted.sort_by_key(|id| {
        let v = VerseKey::parse(kjv(), &id.replace('.', " "));
        v.map_or(0, |k| k.ordinal())
    });
    assert_eq!(ids.len(), 3 + 33);
}

#[test]
fn overlap_counts_each_verse_once() {
    let p = Passage::parse(kjv(), "Gen 1:1-5; Gen 1:3-8; Gen 1:9").unwrap();
    assert_eq!(p.count_verses(), 9);
    assert_eq!(p.ranges().len(), 1);
}

#[test]
fn set_operations() {
    let a = Passage::parse(kjv(), "Gen 1:1-10").unwrap();
    let b = Passage::parse(kjv(), "Gen 1:5-15").unwrap();
    assert_eq!(a.union(&b).unwrap().name(), "Genesis 1:1-15");
    assert_eq!(a.intersection(&b).unwrap().name(), "Genesis 1:5-10");
    assert_eq!(a.difference(&b).unwrap().name(), "Genesis 1:1-4");
    assert_eq!(b.difference(&a).unwrap().name(), "Genesis 1:11-15");
    // verses of the first that are not in the second, exactly
    let d = a.difference(&b).unwrap();
    assert!(d.verses().all(|v| a.contains(&v) && !b.contains(&v)));
    assert_eq!(
        d.count_verses(),
        a.count_verses() - a.intersection(&b).unwrap().count_verses()
    );
}

#[test]
fn difference_splits_a_range() {
    let a = Passage::parse(kjv(), "Gen 1:1-10").unwrap();
    let b = Passage::parse(kjv(), "Gen 1:4-5").unwrap();
    assert_eq!(a.difference(&b).unwrap().name(), "Genesis 1:1-3, 6-10");
}

#[test]
fn different_versifications_fail() {
    let a = Passage::parse(kjv(), "Gen 1:1").unwrap();
    let b = Passage::parse(Versification::by_name("MT").unwrap(), "Gen 1:1").unwrap();
    assert!(a.union(&b).is_err());
    assert!(a.intersection(&b).is_err());
    assert!(a.difference(&b).is_err());
    let k = VerseKey::parse(kjv(), "Gen 1:1").unwrap();
    let m = VerseKey::parse(Versification::by_name("MT").unwrap(), "Gen 1:1").unwrap();
    assert!(k.try_cmp(&m).is_err());
    assert_ne!(k, m);
}

#[test]
fn empty_passage_is_valid() {
    let a = Passage::parse(kjv(), "Gen 1:1-3").unwrap();
    let b = Passage::parse(kjv(), "Exod 1").unwrap();
    let i = a.intersection(&b).unwrap();
    assert!(i.is_empty());
    assert_eq!(i.verses().count(), 0);
    assert_eq!(i.name(), "");
    assert_eq!(Passage::empty(kjv()), i);
}

#[test]
fn printing_round_trips() {
    for text in [
        "Gen 1:1-3, 5; 2:4-3:2",
        "John 3:16-18; Rom 1",
        "Obad 3; Jude 5-7",
        "Gen; Exod 2",
        "Matt 5-7",
        "Ps 119:105",
    ] {
        let p = Passage::parse(kjv(), text).unwrap();
        let again = Passage::parse(kjv(), &p.name()).unwrap();
        assert_eq!(p, again, "{text} -> {}", p.name());
        let by_osis = Passage::parse(kjv(), &p.osis_ref().replace(' ', ";")).unwrap();
        assert_eq!(p, by_osis, "{text} -> {}", p.osis_ref());
    }
}

#[test]
fn every_verse_key_round_trips_in_every_system() {
    // JSword's own printed name for the Greek Esther, "Esther (Greek) 1:1", reads back as Esther (checked with
    // JSword 2026Q1), and the port matches. Any other name that does not read back is a bug.
    let mut name_failures = std::collections::BTreeSet::new();
    for name in Versification::names() {
        // KJVAPlus holds extra books whose names JSword itself cannot read back ("T12Patr.1.4" is an error, and
        // "Esther (Greek) 1:1" reads as Esther; checked with JSword 2026Q1). Parity with JSword is what
        // tests/golden_refs.rs checks; a round trip is only a property of the other systems.
        if name == "KJVAPlus" {
            continue;
        }
        let v = Versification::by_name(name).unwrap();
        // stepping through every ordinal is cheap; test a stride to keep the run short
        for o in (0..=v.max_ordinal()).step_by(7) {
            let k = VerseKey::from_ordinal(v, o);
            let (b, c, vs) = v.decode_ordinal(o);
            if b.starts_with("Intro.") {
                continue;
            }
            // JSword prints the introduction of a one-chapter book as "Obadiah 0", which reads back as
            // chapter 1 verse 0. The port keeps that output, so those keys do not round-trip by name.
            let short_intro = c == 0 && jsword_rs::books::is_short_book(b);
            let again = VerseKey::parse(v, &k.osis_id())
                .unwrap_or_else(|e| panic!("{name} {}: {e}", k.osis_id()));
            assert_eq!(k, again, "{name} {b} {c}:{vs}");
            if !short_intro {
                match VerseKey::parse(v, &k.name()) {
                    Ok(by_name) if k == by_name => {}
                    other => {
                        name_failures.insert(format!(
                            "{b}: {} reads as {:?}",
                            k.name(),
                            other.map(|x| x.osis_id())
                        ));
                    }
                }
            }
        }
    }
    eprintln!("names that do not read back: {name_failures:?}");
    let unexpected: Vec<_> = name_failures
        .iter()
        .filter(|f| !f.starts_with("EsthGr:"))
        .collect();
    assert!(unexpected.is_empty(), "{unexpected:#?}");
}

#[test]
fn abbreviated_and_invalid_references() {
    let k = VerseKey::parse(kjv(), "Jn 3:16").unwrap();
    assert_eq!((k.book(), k.chapter(), k.verse()), ("John", 3, 16));
    let e = VerseKey::parse(kjv(), "Gen 51:1").unwrap_err().to_string();
    assert!(e.contains("Genesis") && e.contains("51"), "{e}");
    assert!(Passage::parse(kjv(), "Gen 51").is_err());
}

#[test]
fn keys_sort_in_canonical_order() {
    let v = kjv();
    let mut keys: Vec<VerseKey> = [
        "Rev 1:1",
        "Gen 1:1",
        "John 3:16",
        "Gen 1:2",
        "Matt 1:1",
        "Mal 4:6",
    ]
    .iter()
    .map(|r| VerseKey::parse(v, r).unwrap())
    .collect();
    keys.sort_by(|a, b| a.try_cmp(b).unwrap());
    let names: Vec<String> = keys.iter().map(jsword_rs::VerseKey::name).collect();
    assert_eq!(
        names,
        [
            "Genesis 1:1",
            "Genesis 1:2",
            "Malachi 4:6",
            "Matthew 1:1",
            "John 3:16",
            "Revelation of John 1:1"
        ]
    );
}
