//! OSIS structure parity with Java `JSword` (tools/golden/OsisDump.java).
//!
//! For every verse of the OSIS Bible modules, Java's normalised OSIS (what `OSISFilter` returns) was
//! walked into a structure string: element names, sorted attribute names, text lengths. The golden file
//! holds a roll-up hash over all verses that parsed as plain XML, and a sample with the full string.
//! Here the same walk is made over the typed tree from `osis::parse`.
//!
//! Verses `JSword` could not parse as XML (it strips tags to recover) are listed by reference. The Rust parser
//! repairs them differently, keeping their structure, so for those the test only checks that Rust warns.

#![allow(
    clippy::cast_possible_truncation,
    clippy::format_collect,
    clippy::items_after_statements,
    clippy::many_single_char_names,
    clippy::needless_for_each,
    reason = "test code: the sizes are small and known, and style matters less here"
)]

mod common;

use jsword_rs::module::{discover, supported};
use jsword_rs::osis::{self, Node};
use jsword_rs::sword::Module;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::sync::Arc;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn counts(nodes: &[Node]) -> (usize, usize) {
    let (mut elements, mut texts) = (0, 0);
    fn go(n: &Node, e: &mut usize, t: &mut usize) {
        if let Node::Text { .. } = n {
            *t += 1;
        } else {
            *e += 1;
        }
        n.children().iter().for_each(|c| go(c, e, t));
    }
    nodes.iter().for_each(|n| go(n, &mut elements, &mut texts));
    (elements, texts)
}

struct Ours {
    reference: String,
    line: String,
    sig: String,
    warned: bool,
    fields: [usize; 5],
    text_sha: String,
}

fn ours(reference: String, raw: &str) -> Ours {
    let doc = osis::parse(raw);
    let sig = osis::structure(&doc.nodes);
    let (words, strongs, morphs) = osis::word_counts(&doc.nodes);
    let (elements, texts) = counts(&doc.nodes);
    let text_sha = hex(&Sha256::digest(osis::text_runs(&doc.nodes).as_bytes()));
    let line = format!(
        "{reference}\t{words}\t{strongs}\t{morphs}\t{elements}\t{texts}\t{text_sha}\t{}\n",
        hex(&Sha256::digest(sig.as_bytes()))
    );
    Ours {
        reference,
        line,
        sig,
        warned: !doc.warnings.is_empty(),
        fields: [words, strongs, morphs, elements, texts],
        text_sha,
    }
}

#[test]
fn osis_structure_matches_java() {
    let storage = common::storage();
    let storage: Arc<dyn jsword_rs::storage::Storage> = Arc::new(storage);
    let infos = supported(discover(storage.as_ref()).unwrap());
    let gold: Value = serde_json::from_str(
        &std::fs::read_to_string(common::module_golden_path("osis.json")).unwrap(),
    )
    .unwrap();
    let mut failures = Vec::new();
    let mut checked = 0;
    let mut total = 0;
    for (id, g) in gold.as_object().unwrap() {
        let info = infos
            .iter()
            .find(|i| i.id() == id)
            .unwrap_or_else(|| panic!("module {id} missing"));
        let m = Module::open(storage.clone(), info).unwrap();
        let v = m.versification();
        let mut rolled = Sha256::new();
        let mut strict = 0usize;
        let mut warned: BTreeSet<String> = BTreeSet::new();
        let mut rows: Vec<Ours> = Vec::new();
        let java_repaired: BTreeSet<String> = g["repaired_refs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_str().unwrap().to_string())
            .collect();
        for o in m.entry_ordinals().unwrap() {
            let raw = m.read_ordinal(o).unwrap();
            if raw.is_empty() {
                continue;
            }
            let (b, c, vs) = v.decode_ordinal(o);
            let r = ours(format!("{b}.{c}.{vs}"), &raw);
            total += 1;
            if r.warned {
                warned.insert(r.reference.clone());
            } else {
                rolled.update(r.line.as_bytes());
                strict += 1;
            }
            rows.push(r);
        }
        if warned != java_repaired {
            let only_rust: Vec<_> = warned.difference(&java_repaired).take(5).collect();
            let only_java: Vec<_> = java_repaired.difference(&warned).take(5).collect();
            failures.push(format!("{id}: verses repaired differ. Rust only {only_rust:?} ({}); Java only {only_java:?} ({})", warned.difference(&java_repaired).count(), java_repaired.difference(&warned).count()));
        }
        // The sample carries the full structure strings, so a difference shows what changed.
        let mut detail = String::new();
        for s in g["sample"].as_array().unwrap() {
            let r = s["ref"].as_str().unwrap();
            let Some(x) = rows.iter().find(|x| x.reference == r) else {
                detail = format!("sample {r} is missing in Rust");
                break;
            };
            if x.sig != s["sig"].as_str().unwrap() {
                detail = format!(
                    "sample {r}:\n  java {}\n  rust {}",
                    s["sig"].as_str().unwrap(),
                    x.sig
                );
                break;
            }
            let want: Vec<usize> = ["words", "strongs", "morphs", "elements", "texts"]
                .iter()
                .map(|k| s[k].as_u64().unwrap() as usize)
                .collect();
            if want != x.fields || s["text_sha256"].as_str().unwrap() != x.text_sha {
                detail = format!(
                    "sample {r}: counts or text differ. java {want:?} rust {:?}",
                    x.fields
                );
                break;
            }
        }
        if !detail.is_empty()
            || strict as u64 != g["strict_verses"].as_u64().unwrap()
            || hex(&rolled.finalize()) != g["rollup_sha256"].as_str().unwrap()
        {
            failures.push(format!(
                "{id}: strict verses java {} rust {strict}; roll-up or sample differs. {detail}",
                g["strict_verses"]
            ));
        }
        checked += 1;
    }
    eprintln!("osis: {checked} modules, {total} verses compared");
    assert!(
        checked >= common::at_least(7, 6),
        "expected at least {} OSIS test modules, checked {checked}",
        common::at_least(7, 6)
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn module_reads_a_verse_as_a_document() {
    let storage = common::storage();
    let storage: Arc<dyn jsword_rs::storage::Storage> = Arc::new(storage);
    let infos = supported(discover(storage.as_ref()).unwrap());
    let open = |id: &str| {
        Module::open(
            storage.clone(),
            infos.iter().find(|i| i.id() == id).unwrap(),
        )
        .unwrap()
    };

    // Words with Strong's numbers and morphology, poetry lines with indentation. The complete modules
    // are used when they are there; the fixtures hold a synthetic module with the same markup.
    let (words_in, poetry_in, poetry_ref) = if common::full_run() {
        ("MorphGNT", "BSB", ("Matt", 5, 3))
    } else {
        ("SynNRSV", "SynNRSV", ("John", 1, 12))
    };
    let doc = open(words_in).read_verse_doc("John", 1, 1).unwrap();
    assert_eq!(doc.warnings, Vec::<jsword_rs::xml::Warning>::new());
    let (words, strongs, morphs) = osis::word_counts(&doc.nodes);
    assert!(
        words >= 4 && strongs == words && morphs == words,
        "{words} {strongs} {morphs}"
    );
    let Node::Word(first) = &doc.nodes[0] else {
        panic!("{:?}", doc.nodes[0])
    };
    assert!(
        !first.strongs.is_empty()
            && first.morph.len() == 1
            && first.morph[0].starts_with("robinson:"),
        "{first:?}"
    );

    let doc = open(poetry_in)
        .read_verse_doc(poetry_ref.0, poetry_ref.1, poetry_ref.2)
        .unwrap();
    if common::full_run() {
        assert!(
            doc.nodes
                .iter()
                .any(|n| matches!(n, Node::Line(l) if l.indent == Some(2))),
            "poetry lines keep their indentation"
        );
    } else {
        // the synthetic verse puts its lines inside a line group
        assert!(
            serde_json::to_string(&doc)
                .unwrap()
                .contains("\"indent\":2"),
            "poetry lines keep their indentation"
        );
    }

    // The whole document goes to JSON and back.
    let json = serde_json::to_string(&doc).unwrap();
    assert_eq!(serde_json::from_str::<osis::Document>(&json).unwrap(), doc);
}
