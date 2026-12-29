//! Verse mapping parity with Java `JSword` (tools/golden/MapDump.java).
//!
//! Java mapped every verse of every versification system into each of the other 18 with
//! `VersificationsMapper.mapVerse` and recorded, per ordered pair, a roll-up hash over all results (reference
//! and mapped OSIS reference), counts, and a few sample verses. Needs no module files.

#![allow(
    clippy::cast_possible_truncation,
    clippy::format_collect,
    reason = "test code: the sizes are small and known, and style matters less here"
)]

use jsword_rs::mapping::map_verse;
use jsword_rs::reference::VerseKey;
use jsword_rs::versification::Versification;
use serde_json::Value;
use sha2::{Digest, Sha256};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Every verse of a system the way the Java dump walks them: by ordinal, without the introductions to the
/// whole Bible and to the testaments, and with each book's and chapter's own introduction slot.
fn verses(v: &'static Versification) -> Vec<VerseKey> {
    let mut out = Vec::new();
    for b in &v.books {
        if b.osis.starts_with("Intro.") {
            continue;
        }
        for (c, &last) in b.last_verse.iter().enumerate() {
            for vs in 0..=last {
                out.push(VerseKey::from_ordinal(v, v.ordinal(&b.osis, c as u32, vs)));
            }
        }
    }
    out
}

#[test]
fn mapping_matches_java_for_every_verse_and_every_pair() {
    let gold: Value = serde_json::from_str(
        &std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/mapping.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let mut failures = Vec::new();
    let mut pairs = 0;
    let mut total = 0usize;
    for (pair, g) in gold.as_object().unwrap() {
        let (src, tgt) = pair.split_once('>').unwrap();
        let (sv, tv) = (
            Versification::by_name(src).unwrap(),
            Versification::by_name(tgt).unwrap(),
        );
        let mut roll = Sha256::new();
        let (mut n, mut same, mut empty, mut errors, mut changed, mut phantom) =
            (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
        let mut ours: Vec<(String, String)> = Vec::new();
        for k in verses(sv) {
            let mine = k.osis_id();
            let res = match map_verse(&k, tv) {
                Ok(p) => p.osis_ref(),
                Err(_) => "ERR:ClassCastException".to_string(),
            };
            // JSword maps the introduction of a book the target lacks to a phantom "verse" of that book, which
            // the golden file leaves out. Here the result is empty, and each such verse counts as a phantom.
            if k.chapter() == 0 && k.verse() == 0 && !tv.contains_book(k.book()) {
                assert!(
                    res.is_empty(),
                    "{pair}: {mine} maps to {res} but the target has no such book"
                );
                phantom += 1;
            }
            roll.update(format!("{mine}\t{res}\n").as_bytes());
            n += 1;
            if res.is_empty() {
                empty += 1;
            }
            if res.starts_with("ERR:") {
                errors += 1;
            }
            if res == mine {
                same += 1;
            } else {
                changed += 1;
                ours.push((mine, res));
            }
        }
        total += n as usize;
        let want = |k: &str| g[k].as_u64().unwrap();
        if hex(&roll.finalize()) != g["rollup_sha256"].as_str().unwrap()
            || [n, same, empty, errors, changed, phantom]
                != [
                    want("verses"),
                    want("same"),
                    want("empty"),
                    want("errors"),
                    want("changed"),
                    want("phantom"),
                ]
        {
            let mut detail = String::new();
            for s in g["sample"].as_array().unwrap() {
                let (r, want) = (s[0].as_str().unwrap(), s[1].as_str().unwrap());
                let got = ours
                    .iter()
                    .find(|(m, _)| m == r)
                    .map_or("(unchanged)", |(_, x)| x.as_str());
                if got != want {
                    detail = format!("{r}: java {want:?} rust {got:?}");
                    break;
                }
            }
            failures.push(format!(
                "{pair}: java verses/same/empty/errors/changed/phantom {}/{}/{}/{}/{}/{} rust {n}/{same}/{empty}/{errors}/{changed}/{phantom}. {detail}",
                want("verses"), want("same"), want("empty"), want("errors"), want("changed"), want("phantom")
            ));
        }
        pairs += 1;
    }
    eprintln!(
        "mapping: {pairs} pairs, {total} verse mappings compared, {} pairs differ",
        failures.len()
    );
    assert_eq!(pairs, 342, "19 systems give 342 ordered pairs");
    assert!(
        failures.is_empty(),
        "{} pairs differ. First ones:\n{}",
        failures.len(),
        failures
            .iter()
            .take(15)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
