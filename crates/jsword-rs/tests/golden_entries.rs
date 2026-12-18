//! Verse and entry text parity with Java JSword (tools/golden/Golden.java).
//!
//! For every module the Java run recorded each entry's reference, length and SHA-256. The golden file keeps a
//! roll-up hash over all of them plus a sample; this test reads the same module with Rust and compares both.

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
        Ok(t) => Row { reference, len: t.len(), sha: hex(&Sha256::digest(t.as_bytes())), error: "" },
        // JSword's golden run records the exception class name; every read failure is a BookException there
        Err(_) => Row { reference, len: 0, sha: hex(&Sha256::digest(b"")), error: "BookException" },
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
        m.keys().unwrap().into_iter().map(|k| row(k.clone(), m.read_entry(&k))).collect()
    }
}

#[test]
fn entries_match_java() {
    let Some(storage) = common::storage() else { return };
    let storage: Arc<dyn jsword_rs::storage::Storage> = Arc::new(storage);
    let infos = supported(discover(storage.as_ref()).unwrap());
    let gold: Value = serde_json::from_str(&std::fs::read_to_string(common::golden_path("entries.json")).unwrap()).unwrap();
    let mut checked = 0;
    let mut failures = Vec::new();
    for (id, g) in gold.as_object().unwrap() {
        let info = infos.iter().find(|i| i.id() == id).unwrap_or_else(|| panic!("module {id} missing"));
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
            failures.push(format!("{id}: entries java {} rust {}; {detail}", g["entries"], rows.len()));
        }
        checked += 1;
    }
    assert!(checked >= 10, "expected the 10 test modules, checked {checked}");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
