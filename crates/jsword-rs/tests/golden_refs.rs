//! Reference parsing and printing parity with Java `JSword` (tools/golden/KeyCorpus.java).
//!
//! Each line of `tests/golden/refs.tsv`: versification, reference text, the ranges Java parsed (ordinal pairs, or
//! ERROR), `getName()` and `getOsisRef()`. No module is needed, so this test always runs.

use jsword_rs::versification::Versification;
use jsword_rs::Passage;

#[test]
fn references_match_java() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/golden/refs.tsv"
    ))
    .unwrap();
    let mut failures = Vec::new();
    let mut n = 0;
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let (sys, reference, ranges, name, osis) = (
            f[0],
            f[1],
            f[2],
            f.get(3).copied().unwrap_or(""),
            f.get(4).copied().unwrap_or(""),
        );
        let v = Versification::by_name(sys).unwrap();
        n += 1;
        match Passage::parse(v, reference) {
            Err(_) => {
                if ranges != "ERROR" {
                    failures.push(format!("{sys} {reference:?}: java {ranges} / rust error"));
                }
            }
            Ok(p) => {
                let mine = p
                    .ranges()
                    .iter()
                    .map(|(s, e)| format!("{s}-{e}"))
                    .collect::<Vec<_>>()
                    .join(",");
                if ranges == "ERROR" {
                    failures.push(format!("{sys} {reference:?}: java ERROR / rust {mine}"));
                } else if mine != ranges {
                    failures.push(format!("{sys} {reference:?}: java {ranges} / rust {mine}"));
                } else if p.name() != name {
                    failures.push(format!(
                        "{sys} {reference:?}: name java {name:?} / rust {:?}",
                        p.name()
                    ));
                } else if p.osis_ref() != osis {
                    failures.push(format!(
                        "{sys} {reference:?}: osis java {osis:?} / rust {:?}",
                        p.osis_ref()
                    ));
                }
            }
        }
    }
    assert!(n > 6000);
    assert!(
        failures.is_empty(),
        "{} of {n} differ; first 40:\n{}",
        failures.len(),
        failures
            .iter()
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
