//! Dictionary entries as document trees against Java `JSword` (tools/golden/OsisDump.java).
//!
//! Java reads each entry with the filter of the module's `SourceType`. For the plain-text filter the
//! golden holds the structure (text run lengths and line breaks), and the Rust tree must give the same
//! string. The OSIS filter `JSword` uses for TEI keeps only the text and drops the markup, so for those
//! modules the golden holds the text, and the Rust tree, which keeps the TEI elements, must carry the
//! same text once the elements are left out. The filter also pads each element with a space, so that
//! text is compared without space, tab and newline.

#![allow(
    clippy::assertions_on_result_states,
    clippy::format_collect,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use jsword_rs::module::{discover, supported};
use jsword_rs::osis;
use jsword_rs::sword::Module;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn entry_trees_match_java() {
    if common::full_run() {
        // The golden holds the fixture entries only.
        return;
    }
    let storage: Arc<dyn jsword_rs::storage::Storage> = Arc::new(common::storage());
    let infos = supported(discover(storage.as_ref()).unwrap());
    let gold: Value = serde_json::from_str(
        &std::fs::read_to_string(common::module_golden_path("entrydoc.json")).unwrap(),
    )
    .unwrap();
    let mut failures = Vec::new();
    let mut compared = 0;
    for (id, g) in gold.as_object().unwrap() {
        let info = infos.iter().find(|i| i.id() == id).unwrap();
        let m = Module::open(storage.clone(), info).unwrap();
        for e in g["entries"].as_array().unwrap() {
            let key = e["key"].as_str().unwrap();
            let doc = m.read_entry_doc(key).unwrap();
            let text: String = osis::text_runs(&doc.nodes).replace('\u{1}', "");
            let structured = e["structure"].as_bool().unwrap();
            let bare: String = text.chars().filter(|c| !" \t\n\r".contains(*c)).collect();
            let same = if structured {
                text.encode_utf16().count() as u64 == e["text_len"].as_u64().unwrap()
                    && hex(&Sha256::digest(text.as_bytes())) == e["text_sha256"].as_str().unwrap()
            } else {
                hex(&Sha256::digest(bare.as_bytes())) == e["bare_sha256"].as_str().unwrap()
            };
            if !same {
                failures.push(format!("{id} {key}: text differs"));
            }
            if structured {
                let sig = osis::structure(&doc.nodes);
                if sig != e["sig"].as_str().unwrap() {
                    failures.push(format!(
                        "{id} {key}:\n  java {}\n  rust {sig}",
                        e["sig"].as_str().unwrap()
                    ));
                }
                if !doc.warnings.is_empty() {
                    failures.push(format!("{id} {key}: warnings {:?}", doc.warnings));
                }
            }
            compared += 1;
        }
    }
    assert!(compared >= 27, "compared only {compared} entries");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn module_reads_entries_by_source_type() {
    if common::full_run() {
        return;
    }
    let storage: Arc<dyn jsword_rs::storage::Storage> = Arc::new(common::storage());
    let infos = supported(discover(storage.as_ref()).unwrap());
    let open = |id: &str| {
        Module::open(
            storage.clone(),
            infos.iter().find(|i| i.id() == id).unwrap(),
        )
        .unwrap()
    };
    // The title entry 00000 is all lines, with a break before each.
    let doc = open("StrongsGreek").read_entry_doc("00000").unwrap();
    assert_eq!(doc.warnings.len(), 1, "the stray closing tag is counted");
    assert!(doc
        .nodes
        .iter()
        .any(|n| matches!(n, osis::Node::Unknown(u) if u.tag == "lb")));
    assert!(osis::plain_text(&doc.nodes).contains("DICTIONARIES OF HEBREW AND GREEK WORDS"));
    // Strong's keys are read in any form, and a plain-text entry has no markup nodes but breaks.
    let heb = open("StrongsHebrew").read_entry_doc("H776").unwrap();
    assert_eq!(heb.warnings, Vec::<jsword_rs::xml::Warning>::new());
    assert!(osis::plain_text(&heb.nodes).contains("'erets"));
    // A source type with no parser here is refused, not guessed.
    let err = open("SynDict").read_entry_doc("Aaron").unwrap_err();
    assert!(matches!(err, jsword_rs::Error::Unsupported { .. }), "{err}");
    // Not a dictionary at all.
    assert!(open("ASV").read_entry_doc("x").is_err());
}
