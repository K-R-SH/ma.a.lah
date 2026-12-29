//! Discovery and configuration parity with Java `JSword` (tools/golden/ConfGolden.java).

#![allow(
    clippy::format_collect,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use jsword_rs::module::{discover, supported};
use jsword_rs::storage::MemStorage;
use serde_json::Value;
use sha2::{Digest, Sha256};

fn short(v: &str) -> String {
    if v.chars().count() <= 64 {
        v.to_string()
    } else {
        format!("sha256:{}", hex(&Sha256::digest(v.as_bytes())))
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

const SKIP: &[&str] = &[
    "Lang",
    "Category",
    "GlossaryFrom",
    "GlossaryTo",
    "IndexStatus",
    "LibraryURI",
    "LibraryURL",
    "LocationURI",
    "LocationURL",
];

fn golden_rows() -> Vec<Value> {
    std::fs::read_to_string(common::module_golden_path("conf.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn configuration_matches_java() {
    let storage = common::storage();
    let modules = supported(discover(&storage).unwrap());
    let gold = golden_rows();
    let ids: Vec<&str> = modules
        .iter()
        .map(jsword_rs::module::ModuleInfo::id)
        .collect();
    let gold_ids: Vec<&str> = gold.iter().map(|g| g["id"].as_str().unwrap()).collect();
    assert_eq!(ids, gold_ids);

    let mut problems = Vec::new();
    for m in &modules {
        let g = gold.iter().find(|g| g["id"] == m.id()).unwrap();
        let props = g["props"].as_object().unwrap();
        let mut ours: Vec<String> = m
            .conf
            .property_keys()
            .into_iter()
            .filter(|k| !SKIP.contains(&k.as_str()))
            .collect();
        ours.sort();
        let theirs: Vec<&String> = props.keys().collect();
        for k in &ours {
            match props.get(k) {
                None => problems.push(format!("{}: extra key {k}", m.id())),
                Some(v) => {
                    let mine = short(&m.conf.property(k).unwrap());
                    if v.as_str().unwrap() != mine {
                        problems.push(format!("{}: {k}: java {:?} rust {:?}", m.id(), v, mine));
                    }
                }
            }
        }
        for k in theirs {
            if !ours.contains(k) {
                problems.push(format!("{}: missing key {k}", m.id()));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} differences:\n{}",
        problems.len(),
        problems.join("\n")
    );
}

#[test]
fn module_summary_matches_java() {
    let storage = common::storage();
    let modules = supported(discover(&storage).unwrap());
    for line in std::fs::read_to_string(common::module_golden_path("modules.jsonl"))
        .unwrap()
        .lines()
    {
        let g: Value = serde_json::from_str(line).unwrap();
        let id = g["id"].as_str().unwrap();
        let m = modules
            .iter()
            .find(|m| m.id() == id)
            .unwrap_or_else(|| panic!("module {id} not found"));
        let c = &m.conf;
        let java_cat = match m.category() {
            "Lexicons / Dictionaries" => "Dictionaries",
            "Daily Devotional" => "Daily Devotionals",
            "Generic Books" => "General Books",
            other => other,
        };
        assert_eq!(g["category"], java_cat, "{id} category");
        assert_eq!(
            g["driver"].as_str().unwrap(),
            c.get("ModDrv").unwrap(),
            "{id} driver"
        );
        assert_eq!(
            g["versification"].as_str().unwrap(),
            c.get("Versification").unwrap(),
            "{id} versification"
        );
        for (gk, key) in [
            ("source", "SourceType"),
            ("compress", "CompressType"),
            ("block", "BlockType"),
        ] {
            // JSword prints "null" for keys a module does not hold; defaults apply only to held keys.
            let held = c.property(key);
            assert_eq!(
                g[gk].as_str().unwrap(),
                held.as_deref().unwrap_or("null"),
                "{id} {key}"
            );
        }
        let feat = c.property("Feature");
        assert_eq!(
            g["feature"].as_str().unwrap(),
            feat.as_deref().unwrap_or("null"),
            "{id} Feature"
        );
    }
}

#[test]
fn empty_root_lists_nothing() {
    let s = MemStorage::new();
    assert!(discover(&s).unwrap().is_empty());
}

#[test]
fn latin1_conf_is_still_listed_with_a_warning() {
    let mut s = MemStorage::new();
    s.insert(
        "mods.d/x.conf",
        b"[X]\nDescription=Test\nModDrv=zText\nCopyright=\xA9 1999\n".to_vec(),
    );
    let found = discover(&s).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id(), "X");
    assert!(found[0].conf.warnings.iter().any(|w| w.contains("UTF-8")));
}

#[test]
fn in_memory_storage_gives_the_same_result_as_disk() {
    let root = common::modules_root();
    // only the small conf folder is needed for discovery
    let mut mem = MemStorage::new();
    for e in std::fs::read_dir(root.join("mods.d")).unwrap() {
        let p = e.unwrap().path();
        mem.insert(
            &format!("mods.d/{}", p.file_name().unwrap().to_string_lossy()),
            std::fs::read(&p).unwrap(),
        );
    }
    let disk = discover(&common::storage()).unwrap();
    let ram = discover(&mem).unwrap();
    assert_eq!(disk.len(), ram.len());
    for (a, b) in disk.iter().zip(&ram) {
        assert_eq!(a.id(), b.id());
        for k in a.conf.property_keys() {
            assert_eq!(a.conf.property(&k), b.conf.property(&k));
        }
    }
}
