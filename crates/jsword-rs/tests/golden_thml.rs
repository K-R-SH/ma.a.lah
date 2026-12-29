//! `ThML` commentaries against Java `JSword` (tools/golden/ThmlDump.java).
//!
//! For every entry the golden holds the `osisRef` of each reference `JSword`'s `ThML` filter makes, in
//! order, and a hash of the entry's text. CI compares the TSK fixture. To compare a complete module,
//! set `JSWORD_RS_MODULES` to it and `JSWORD_RS_THML` to the `<module>.thml.jsonl` that `ThmlDump`
//! wrote from it: the test prints every entry that differs.
//!
//! An entry `JSword` could not read as XML is skipped: it removes the tags to recover, references
//! included, while the Rust parser keeps them.

#![allow(
    clippy::format_collect,
    reason = "test code: the sizes are small and known, and style matters less here"
)]

mod common;

use jsword_rs::module::{discover, supported};
use jsword_rs::osis::{self, Node};
use jsword_rs::sword::Module;
use jsword_rs::VerseKey;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn references(nodes: &[Node], out: &mut Vec<String>) {
    for n in nodes {
        if let Node::Reference(r) = n {
            out.push(r.target.clone().unwrap_or_else(|| "null".into()));
        }
        references(n.children(), out);
    }
}

#[test]
fn commentary_references_match_java() {
    let full = std::env::var_os("JSWORD_RS_THML");
    if common::full_run() && full.is_none() {
        return;
    }
    let entries: Vec<Value> = match &full {
        Some(path) => std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect(),
        None => serde_json::from_str::<Value>(
            &std::fs::read_to_string(common::module_golden_path("thml.json")).unwrap(),
        )
        .unwrap()["TSK"]
            .as_array()
            .unwrap()
            .clone(),
    };
    let storage: Arc<dyn jsword_rs::storage::Storage> = Arc::new(common::storage());
    let infos = supported(discover(storage.as_ref()).unwrap());
    let info = infos.iter().find(|i| i.id() == "TSK").unwrap();
    let tsk = Module::open(storage.clone(), info).unwrap();

    let (mut compared, mut skipped, mut failures) = (0, 0, Vec::new());
    for e in &entries {
        if !e["strict"].as_bool().unwrap() {
            skipped += 1;
            continue;
        }
        let name = e["ref"].as_str().unwrap();
        let key = VerseKey::parse(tsk.versification(), name).unwrap();
        let doc = tsk.read_ordinal_doc(key.ordinal()).unwrap();
        let mut ours = Vec::new();
        references(&doc.nodes, &mut ours);
        let theirs = e["refs"].as_str().unwrap();
        if ours.join("|") != theirs {
            failures.push(format!(
                "{name}: references\n  java {theirs}\n  rust {}",
                ours.join("|")
            ));
        }
        let text = osis::text_runs(&doc.nodes).replace('\u{1}', "");
        let same = match e["text"].as_str() {
            Some(t) => t == text,
            None => e["text_sha256"].as_str().unwrap() == hex(&Sha256::digest(text.as_bytes())),
        };
        if !same {
            failures.push(format!("{name}: text differs: {text:?}"));
        }
        compared += 1;
    }
    println!(
        "compared {compared}, not XML {skipped}, differ {}",
        failures.len()
    );
    for f in failures.iter().take(60) {
        println!("{f}");
    }
    assert!(failures.is_empty(), "{} entries differ", failures.len());
    assert!(compared > 50, "only {compared} entries compared");
}
