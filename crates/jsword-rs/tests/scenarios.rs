//! Scenarios from the `sword-module-reading` spec, on small modules built in memory.

#![allow(
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    clippy::items_after_statements,
    clippy::unwrap_in_result,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

use flate2::{write::ZlibEncoder, Compression};
use jsword_rs::module::{discover, supported};
use jsword_rs::storage::MemStorage;
use jsword_rs::sword::Module;
use jsword_rs::versification::Versification;
use jsword_rs::Error;
use std::io::Write;
use std::sync::Arc;

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut e = ZlibEncoder::new(Vec::new(), Compression::default());
    e.write_all(data).unwrap();
    e.finish().unwrap()
}

/// A KJV zText module, old testament only, one compressed block. `entries` are (ordinal, bytes).
fn ztext(conf_extra: &str, block: char, entries: &[(u32, &[u8])]) -> MemStorage {
    let v = Versification::kjv();
    let n = v.count(Some(jsword_rs::versification::Testament::Old)) as usize;
    let mut idx = vec![0u8; n * 10];
    let mut block_data = Vec::new();
    for (ord, bytes) in entries {
        let at = *ord as usize * 10;
        idx[at..at + 4].copy_from_slice(&0u32.to_le_bytes());
        idx[at + 4..at + 8].copy_from_slice(&(block_data.len() as u32).to_le_bytes());
        idx[at + 8..at + 10].copy_from_slice(&(bytes.len() as u16).to_le_bytes());
        block_data.extend_from_slice(bytes);
    }
    let z = zlib(&block_data);
    let mut bzs = Vec::new();
    bzs.extend_from_slice(&0u32.to_le_bytes());
    bzs.extend_from_slice(&(z.len() as u32).to_le_bytes());
    bzs.extend_from_slice(&(block_data.len() as u32).to_le_bytes());
    let mut s = MemStorage::new();
    s.insert(
        "mods.d/t.conf",
        format!("[T]\nDescription=Test\nModDrv=zText\nCompressType=ZIP\nBlockType=BOOK\nEncoding=UTF-8\nDataPath=./modules/texts/ztext/t/\n{conf_extra}").into_bytes(),
    );
    s.insert(&format!("modules/texts/ztext/t/ot.{block}zs"), bzs);
    s.insert(&format!("modules/texts/ztext/t/ot.{block}zv"), idx);
    s.insert(&format!("modules/texts/ztext/t/ot.{block}zz"), z);
    s
}

fn open(s: MemStorage) -> Result<Module, Error> {
    let s: Arc<dyn jsword_rs::storage::Storage> = Arc::new(s);
    let infos = supported(discover(s.as_ref()).unwrap());
    Module::open(s, &infos[0])
}

fn ord(b: &str, c: u32, v: u32) -> u32 {
    Versification::kjv().ordinal(b, c, v)
}

#[test]
fn chapter_heading_is_its_own_text_or_empty_never_verse_one() {
    let m = open(ztext(
        "",
        'b',
        &[
            (ord("Gen", 1, 0), b"Chapter one heading"),
            (ord("Gen", 1, 1), b"In the beginning"),
            (ord("Gen", 2, 1), b"Thus"),
        ],
    ))
    .unwrap();
    assert_eq!(m.read_verse("Gen", 1, 0).unwrap(), "Chapter one heading");
    assert_eq!(m.read_verse("Gen", 1, 1).unwrap(), "In the beginning");
    // Gen 2:0 has no text: empty, and not the text of Gen 2:1
    assert_eq!(m.read_verse("Gen", 2, 0).unwrap(), "");
}

#[test]
fn empty_verse_is_empty_text_without_error() {
    let m = open(ztext("", 'b', &[(ord("Gen", 1, 1), b"x")])).unwrap();
    assert_eq!(m.read_verse("Gen", 1, 5).unwrap(), "");
}

#[test]
fn invalid_bytes_are_kept_in_raw_and_replaced_in_text() {
    let m = open(ztext("", 'b', &[(ord("Gen", 1, 1), b"a\xffb")])).unwrap();
    let o = ord("Gen", 1, 1);
    assert_eq!(m.read_ordinal_bytes(o).unwrap(), b"a\xffb");
    assert_eq!(m.read_ordinal(o).unwrap(), "a\u{fffd}b");
    // no verse dropped or reordered
    assert_eq!(m.entry_ordinals().unwrap(), vec![o]);
}

#[test]
fn only_files_for_the_declared_block_type_are_read() {
    let mut s = ztext("", 'b', &[(ord("Gen", 1, 1), b"book block text")]);
    // stray chapter-block files with different content
    let stray = ztext("", 'c', &[(ord("Gen", 1, 1), b"STRAY chapter block text")]);
    for f in ["zs", "zv", "zz"] {
        let p = format!("modules/texts/ztext/t/ot.c{f}");
        use jsword_rs::storage::Storage;
        s.insert(&p, stray.read(&p).unwrap());
    }
    let m = open(s).unwrap();
    assert_eq!(m.read_verse("Gen", 1, 1).unwrap(), "book block text");
}

#[test]
fn needs_a_cipher_key() {
    let m = open(ztext("CipherKey=\n", 'b', &[(ord("Gen", 1, 1), b"secret")])).unwrap();
    assert!(m.conf().is_locked());
    match m.read_verse("Gen", 1, 1) {
        Err(Error::KeyNeeded { module }) => assert_eq!(module, "T"),
        other => panic!("expected KeyNeeded, got {other:?}"),
    }
}

#[test]
fn truncated_data_file_names_module_and_file() {
    let mut s = ztext(
        "",
        'b',
        &[(ord("Gen", 1, 1), b"In the beginning God created")],
    );
    use jsword_rs::storage::Storage;
    let full = s.read("modules/texts/ztext/t/ot.bzz").unwrap();
    s.insert(
        "modules/texts/ztext/t/ot.bzz",
        full[..full.len() / 2].to_vec(),
    );
    let m = open(s).unwrap();
    match m.read_verse("Gen", 1, 1) {
        Err(Error::Data { module, file, .. }) => {
            assert_eq!(module, "T");
            assert!(file.ends_with("ot.bzz"), "{file}");
        }
        other => panic!("expected a Data error, got {other:?}"),
    }
}

#[test]
fn missing_data_folder_is_an_error_naming_the_module() {
    let mut s = MemStorage::new();
    s.insert(
        "mods.d/t.conf",
        b"[T]\nDescription=x\nModDrv=zText\nDataPath=./modules/texts/ztext/t/\n".to_vec(),
    );
    match open(s) {
        Err(Error::Data { module, .. }) => assert_eq!(module, "T"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn raw_text_module() {
    // RawText: `ot` holds the text, `ot.vss` has (offset u32, size u16) per ordinal
    let v = Versification::kjv();
    let n = v.count(Some(jsword_rs::versification::Testament::Old)) as usize;
    let mut vss = vec![0u8; n * 6];
    let text = b"Hello";
    let at = ord("Gen", 1, 1) as usize * 6;
    vss[at..at + 4].copy_from_slice(&0u32.to_le_bytes());
    vss[at + 4..at + 6].copy_from_slice(&(text.len() as u16).to_le_bytes());
    let mut s = MemStorage::new();
    s.insert("mods.d/r.conf", b"[R]\nDescription=raw\nModDrv=RawText\nEncoding=UTF-8\nDataPath=./modules/texts/rawtext/r/\n".to_vec());
    s.insert("modules/texts/rawtext/r/ot", text.to_vec());
    s.insert("modules/texts/rawtext/r/ot.vss", vss);
    let m = open(s).unwrap();
    assert_eq!(m.read_verse("Gen", 1, 1).unwrap(), "Hello");
    assert_eq!(m.read_verse("Gen", 1, 2).unwrap(), "");
    assert_eq!(m.entry_ordinals().unwrap(), vec![ord("Gen", 1, 1)]);
}

#[test]
fn raw_dictionary_with_prefix_data_path_and_unknown_key() {
    // RawLD: `<prefix>.idx` has (offset u32, size u16); `<prefix>.dat` holds "KEY\ntext"
    let entries = [
        ("ALPHA", "first entry"),
        ("BETA", "second entry"),
        ("GAMMA", "third entry"),
    ];
    let mut idx = Vec::new();
    let mut dat = Vec::new();
    for (k, t) in entries {
        let rec = format!("{k}\n{t}\n");
        idx.extend_from_slice(&(dat.len() as u32).to_le_bytes());
        idx.extend_from_slice(&(rec.len() as u16).to_le_bytes());
        dat.extend_from_slice(rec.as_bytes());
    }
    let mut s = MemStorage::new();
    s.insert("mods.d/d.conf", b"[D]\nDescription=dict\nModDrv=RawLD\nEncoding=UTF-8\nDataPath=./modules/lexdict/rawld/d/d\n".to_vec());
    s.insert("modules/lexdict/rawld/d/d.idx", idx);
    s.insert("modules/lexdict/rawld/d/d.dat", dat);
    let m = open(s).unwrap();
    assert_eq!(m.keys().unwrap(), ["ALPHA", "BETA", "GAMMA"]);
    assert_eq!(m.read_entry("BETA").unwrap(), "second entry");
    // lookups are case-insensitive, as in JSword
    assert_eq!(m.read_entry("gamma").unwrap(), "third entry");
    match m.read_entry("DELTA") {
        Err(Error::KeyNotFound { module, key }) => {
            assert_eq!(module, "D");
            assert_eq!(key, "DELTA");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn bad_reference_is_an_error_not_a_panic() {
    let m = open(ztext("", 'b', &[])).unwrap();
    assert!(matches!(
        m.read_verse("Gen", 99, 1),
        Err(Error::NoSuchKey(_))
    ));
    assert!(matches!(
        m.read_verse("Nope", 1, 1),
        Err(Error::NoSuchKey(_))
    ));
}

#[test]
fn plain_text_verses_are_read_as_text_and_markup_is_left_alone() {
    for conf in ["", "SourceType=Plaintext\n", "SourceType=Plain\n"] {
        let m = open(ztext(conf, 'b', &[(ord("Gen", 1, 1), b"a < b\nc")])).unwrap();
        let doc = m.read_verse_doc("Gen", 1, 1).unwrap();
        assert_eq!(
            doc,
            jsword_rs::osis::plain_text_document("a < b\nc"),
            "{conf:?}"
        );
    }
    let m = open(ztext("SourceType=GBF\n", 'b', &[(ord("Gen", 1, 1), b"x")])).unwrap();
    assert!(matches!(
        m.read_verse_doc("Gen", 1, 1),
        Err(Error::Unsupported { .. })
    ));
}
