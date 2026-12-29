//! Verse and entry text parity with Java `JSword` (tools/golden/Golden.java).
//!
//! For every module the Java run recorded each entry's reference, length and SHA-256. The golden file keeps a
//! roll-up hash over all of them plus a sample; this test reads the same module with Rust and compares both.

#![allow(
    clippy::format_collect,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use jsword_rs::module::{discover, supported};
use jsword_rs::sword::Module;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

struct Row {
    reference: String,
    len: usize,
    sha: String,
    error: &'static str,
}

fn row(reference: String, text: Result<String, jsword_rs::Error>) -> Row {
    match text {
        Ok(t) => Row {
            reference,
            len: t.len(),
            sha: hex(&Sha256::digest(t.as_bytes())),
            error: "",
        },
        // JSword's golden run records the exception class name; every read failure is a BookException there
        Err(_) => Row {
            reference,
            len: 0,
            sha: hex(&Sha256::digest(b"")),
            error: "BookException",
        },
    }
}

fn rows_for(m: &Module) -> Vec<Row> {
    if m.is_verse_keyed() {
        let v = m.versification();
        m.entry_ordinals()
            .unwrap()
            .into_iter()
            .map(|o| {
                let (b, c, vs) = v.decode_ordinal(o);
                row(format!("{b}.{c}.{vs}"), m.read_ordinal(o))
            })
            .collect()
    } else {
        m.keys()
            .unwrap()
            .into_iter()
            .map(|k| row(k.clone(), m.read_entry(&k)))
            .collect()
    }
}

#[test]
fn entries_match_java() {
    let storage = common::storage();
    let storage: Arc<dyn jsword_rs::storage::Storage> = Arc::new(storage);
    let infos = supported(discover(storage.as_ref()).unwrap());
    let gold: Value = serde_json::from_str(
        &std::fs::read_to_string(common::module_golden_path("entries.json")).unwrap(),
    )
    .unwrap();
    let mut checked = 0;
    let mut failures = Vec::new();
    for (id, g) in gold.as_object().unwrap() {
        let info = infos
            .iter()
            .find(|i| i.id() == id)
            .unwrap_or_else(|| panic!("module {id} missing"));
        let m = Module::open(storage.clone(), info).unwrap();
        let rows = rows_for(&m);
        let mut roll = Sha256::new();
        for r in &rows {
            roll.update(format!("{}\t{}\t{}\t{}\n", r.reference, r.len, r.sha, r.error).as_bytes());
        }
        let ours = hex(&roll.finalize());
        let want = g["rollup_sha256"].as_str().unwrap();
        if ours != want || rows.len() as u64 != g["entries"].as_u64().unwrap() {
            // find the first differing sample for a useful message
            let mut detail = String::new();
            for s in g["sample"].as_array().unwrap() {
                let r = s["ref"].as_str().unwrap();
                match rows.iter().find(|x| x.reference == r) {
                    None => {
                        detail = format!("sample {r} is missing in Rust");
                        break;
                    }
                    Some(x) if x.sha != s["sha256"].as_str().unwrap() => {
                        detail = format!("sample {r}: java len {} rust len {}", s["len"], x.len);
                        break;
                    }
                    _ => {}
                }
            }
            failures.push(format!(
                "{id}: entries java {} rust {}; {detail}",
                g["entries"],
                rows.len()
            ));
        }
        checked += 1;
    }
    assert!(
        checked >= common::at_least(10, 10),
        "expected at least {} test modules, checked {checked}",
        common::at_least(10, 10)
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn in_memory_storage_gives_the_same_entries_as_disk() {
    let root = common::modules_root();
    let mem: Arc<dyn jsword_rs::storage::Storage> =
        Arc::new(jsword_rs::storage::MemStorage::from_dir(&root).unwrap());
    let disk: Arc<dyn jsword_rs::storage::Storage> =
        Arc::new(jsword_rs::storage::FsStorage::new(&root));
    for id in ["TSK", "StrongsGreek", "ASV"] {
        let a = supported(discover(mem.as_ref()).unwrap());
        let b = supported(discover(disk.as_ref()).unwrap());
        let ma = Module::open(mem.clone(), a.iter().find(|i| i.id() == id).unwrap()).unwrap();
        let mb = Module::open(disk.clone(), b.iter().find(|i| i.id() == id).unwrap()).unwrap();
        let (ra, rb) = (rows_for(&ma), rows_for(&mb));
        assert_eq!(ra.len(), rb.len(), "{id}");
        assert!(
            ra.iter()
                .zip(&rb)
                .all(|(x, y)| x.reference == y.reference && x.sha == y.sha && x.error == y.error),
            "{id}"
        );
    }
}
