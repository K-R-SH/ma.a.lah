//! Builds the test fixtures in `tests/fixtures`: small SWORD modules that CI can read.
//!
//! Two kinds of module are written:
//!
//! * trimmed copies of real modules that may be redistributed (public domain, CC0, or CC BY with
//!   credit; see THIRD-PARTY-NOTICES.md). Only a few chapters or entries are kept, the module's
//!   own configuration is kept, and the data files are written again with the same driver, block
//!   type and compression;
//! * synthetic modules with invented text, for formats and versification systems that no
//!   redistributable module covers (NRSV, LZSS, 4-byte indexes, `RawText` in Windows-1252, a
//!   dictionary with link entries).
//!
//! Usage: `cargo run -p jsword-rs --example make_fixtures -- <real-module-root> <fixtures-root>`
//!
//! The Java golden programs are then run on the fixtures (tools/golden/README.md) to record what
//! `JSword` reads from them. The real module root is needed only to rebuild the trimmed copies.

#![allow(
    clippy::cast_possible_truncation,
    clippy::chunks_exact_to_as_chunks,
    clippy::expect_used,
    clippy::format_push_string,
    clippy::indexing_slicing,
    clippy::items_after_statements,
    clippy::let_underscore_must_use,
    clippy::many_single_char_names,
    clippy::panic,
    clippy::string_slice,
    clippy::unwrap_used,
    reason = "a developer tool that writes test fixtures; stopping on the first fault is right"
)]

use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression as Level};
use jsword_rs::module::{discover, supported};
use jsword_rs::storage::FsStorage;
use jsword_rs::sword::Module;
use jsword_rs::versification::{Testament, Versification};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

type Entries = BTreeMap<u32, Vec<u8>>;

#[derive(Clone, Copy)]
enum Comp {
    Zip,
    Lzss,
}

struct Out {
    root: PathBuf,
}

impl Out {
    fn write(&self, rel: &str, data: &[u8]) {
        let p = self.root.join(rel.trim_start_matches("./"));
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, data).unwrap();
    }
}

fn le32(v: &mut Vec<u8>, n: u32) {
    v.extend_from_slice(&n.to_le_bytes());
}

fn le16(v: &mut Vec<u8>, n: u32) {
    assert!(
        u16::try_from(n).is_ok(),
        "value {n} does not fit in two bytes"
    );
    v.extend_from_slice(&(n as u16).to_le_bytes());
}

// ------------------------------------------------------------------ compression

fn compress(c: Comp, data: &[u8]) -> Vec<u8> {
    match c {
        Comp::Zip => {
            let mut e = ZlibEncoder::new(Vec::new(), Level::default());
            e.write_all(data).unwrap();
            e.finish().unwrap()
        }
        Comp::Lzss => lzss_compress(data),
    }
}

const RING: usize = 4096;
const MAX_LEN: usize = 18;

/// A greedy LZSS encoder that mirrors the decoder: a 4096-byte ring pre-filled with spaces, a flag
/// byte of eight items (bit set = literal), and 2-byte references (12-bit ring position, 4-bit
/// length minus 3).
fn lzss_compress(input: &[u8]) -> Vec<u8> {
    let mut ring = [b' '; RING + MAX_LEN - 1];
    let mut r = RING - MAX_LEN;
    let mut out = Vec::new();
    let mut i = 0;
    let (mut flag_at, mut items) = (0usize, 8);
    while i < input.len() {
        if items == 8 {
            flag_at = out.len();
            out.push(0);
            items = 0;
        }
        // longest match, simulating the decoder's ring writes while it copies
        let (mut best_len, mut best_pos) = (0, 0);
        for pos in 0..RING {
            let mut len = 0;
            while len < MAX_LEN && i + len < input.len() {
                let s = (pos + len) & (RING - 1);
                let back = (s + RING - r) & (RING - 1);
                let c = if back < len { input[i + back] } else { ring[s] };
                if c != input[i + len] {
                    break;
                }
                len += 1;
            }
            if len > best_len {
                best_len = len;
                best_pos = pos;
            }
        }
        if best_len >= 3 {
            out.push((best_pos & 0xFF) as u8);
            out.push((((best_pos >> 4) & 0xF0) | (best_len - 3)) as u8);
            for k in 0..best_len {
                ring[r] = input[i + k];
                r = (r + 1) & (RING - 1);
            }
            i += best_len;
        } else {
            out[flag_at] |= 1 << items;
            out.push(input[i]);
            ring[r] = input[i];
            r = (r + 1) & (RING - 1);
            i += 1;
        }
        items += 1;
    }
    out
}

// ------------------------------------------------------------------ verse modules

fn data_path(conf: &str) -> String {
    let line = conf
        .lines()
        .find(|l| l.starts_with("DataPath="))
        .expect("DataPath");
    line["DataPath=".len()..]
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_string()
}

/// The entries of one testament: (testament, file name, (ordinal, bytes) in order).
type TestamentEntries<'a> = (Testament, &'static str, Vec<(u32, &'a Vec<u8>)>);

fn testaments<'a>(v: &'a Versification, e: &'a Entries) -> Vec<TestamentEntries<'a>> {
    [(Testament::Old, "ot"), (Testament::New, "nt")]
        .into_iter()
        .map(|(t, n)| {
            (
                t,
                n,
                e.iter()
                    .filter(|(o, _)| v.testament(**o) == t)
                    .map(|(o, b)| (*o, b))
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, _, list)| !list.is_empty())
        .collect()
}

/// Number of index records of a testament (the New Testament file has one extra leading record).
fn records(v: &Versification, t: Testament) -> usize {
    v.count(Some(t)) as usize + usize::from(t == Testament::New)
}

/// zText / zCom (`wide` is the 4-byte variant). `block` is 'b', 'c' or 'v'.
fn write_zverse(
    out: &Out,
    dir: &str,
    v: &Versification,
    e: &Entries,
    block: char,
    wide: bool,
    comp: Comp,
) {
    for (t, name, list) in testaments(v, e) {
        let group = |o: u32| -> String {
            let (book, chapter, _) = v.decode_ordinal(o);
            match block {
                'b' => book.to_string(),
                'c' => format!("{book}.{chapter}"),
                _ => o.to_string(),
            }
        };
        // (index position, block number, start in block, size)
        type Placed = (u32, u32, u32, usize);
        let (mut blocks, mut entries): (Vec<Vec<u8>>, Vec<Placed>) = (Vec::new(), Vec::new());
        let mut last = String::new();
        for (o, bytes) in &list {
            let g = group(*o);
            if g != last || blocks.is_empty() {
                blocks.push(Vec::new());
                last = g;
            }
            let idx = (blocks.len() - 1) as u32;
            let b = blocks.last_mut().unwrap();
            entries.push((v.testament_ordinal(*o), idx, b.len() as u32, bytes.len()));
            b.extend_from_slice(bytes);
        }
        let (mut zs, mut zz) = (Vec::new(), Vec::new());
        for b in &blocks {
            let c = compress(comp, b);
            le32(&mut zs, zz.len() as u32);
            le32(&mut zs, c.len() as u32);
            le32(&mut zs, b.len() as u32);
            zz.extend_from_slice(&c);
        }
        let width = if wide { 12 } else { 10 };
        let mut zv = vec![0u8; records(v, t) * width];
        for (t_ord, blk, start, size) in entries {
            let at = t_ord as usize * width;
            let mut rec = Vec::new();
            le32(&mut rec, blk);
            le32(&mut rec, start);
            if wide {
                le32(&mut rec, size as u32);
            } else {
                le16(&mut rec, size as u32);
            }
            zv[at..at + width].copy_from_slice(&rec);
        }
        out.write(&format!("{dir}/{name}.{block}zs"), &zs);
        out.write(&format!("{dir}/{name}.{block}zv"), &zv);
        out.write(&format!("{dir}/{name}.{block}zz"), &zz);
    }
}

/// `RawText`, `RawCom` (2-byte sizes) and `RawCom4` (4-byte sizes).
fn write_raw(out: &Out, dir: &str, v: &Versification, e: &Entries, datasize: usize) {
    for (t, name, list) in testaments(v, e) {
        let width = 4 + datasize;
        let mut vss = vec![0u8; records(v, t) * width];
        let mut data = Vec::new();
        for (o, bytes) in list {
            let at = v.testament_ordinal(o) as usize * width;
            let mut rec = Vec::new();
            le32(&mut rec, data.len() as u32);
            if datasize == 2 {
                le16(&mut rec, bytes.len() as u32);
            } else {
                le32(&mut rec, bytes.len() as u32);
            }
            vss[at..at + width].copy_from_slice(&rec);
            data.extend_from_slice(bytes);
        }
        out.write(&format!("{dir}/{name}"), &data);
        out.write(&format!("{dir}/{name}.vss"), &vss);
    }
}

/// The entries of the given chapters of a real module (raw bytes), plus each book's introduction.
fn pick(m: &Module, sel: &[(&str, &[u32])]) -> Entries {
    let v = m.versification();
    let mut e = Entries::new();
    for (book, chapters) in sel {
        let mut add = |c: u32, vs: u32| {
            if !v.is_valid(book, c, vs) {
                return;
            }
            let o = v.ordinal(book, c, vs);
            let b = m.read_ordinal_bytes(o).unwrap();
            if !b.is_empty() {
                e.insert(o, b);
            }
        };
        add(0, 0);
        for &c in *chapters {
            for vs in 0..=v.last_verse(book, c) {
                add(c, vs);
            }
        }
    }
    e
}

// ------------------------------------------------------------------ dictionaries

fn u32_at(d: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(d[at..at + 4].try_into().unwrap())
}

/// Records of a real `RawLD` module: the whole `.dat` record of each index entry.
fn read_rawld(root: &Path, prefix: &str) -> Vec<Vec<u8>> {
    let idx = std::fs::read(root.join(format!("{prefix}.idx"))).unwrap();
    let dat = std::fs::read(root.join(format!("{prefix}.dat"))).unwrap();
    idx.chunks_exact(6)
        .map(|r| {
            let (off, size) = (
                u32_at(r, 0) as usize,
                u16::from_le_bytes([r[4], r[5]]) as usize,
            );
            dat[off..off + size].to_vec()
        })
        .collect()
}

/// Records of a real zLD module (ZIP blocks): the key part of the `.dat` record (up to and
/// including its newline) and the entry's bytes from its block.
fn read_zld(root: &Path, prefix: &str) -> Vec<(Vec<u8>, Vec<u8>)> {
    let idx = std::fs::read(root.join(format!("{prefix}.idx"))).unwrap();
    let dat = std::fs::read(root.join(format!("{prefix}.dat"))).unwrap();
    let zdx = std::fs::read(root.join(format!("{prefix}.zdx"))).unwrap();
    let zdt = std::fs::read(root.join(format!("{prefix}.zdt"))).unwrap();
    let mut cache: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
    idx.chunks_exact(8)
        .map(|r| {
            let (off, size) = (u32_at(r, 0) as usize, u32_at(r, 4) as usize);
            let rec = &dat[off..off + size];
            let ke = rec.iter().position(|&b| b == b'\n').unwrap();
            let (blk, ent) = (u32_at(rec, ke + 1), u32_at(rec, ke + 5) as usize);
            let block = cache.entry(blk).or_insert_with(|| {
                let (s, n) = (
                    u32_at(&zdx, blk as usize * 8) as usize,
                    u32_at(&zdx, blk as usize * 8 + 4) as usize,
                );
                let mut out = Vec::new();
                ZlibDecoder::new(&zdt[s..s + n])
                    .read_to_end(&mut out)
                    .unwrap();
                out
            });
            let (start, len) = (
                u32_at(block, 4 + 8 * ent) as usize,
                u32_at(block, 8 + 8 * ent) as usize,
            );
            (rec[..=ke].to_vec(), block[start..start + len].to_vec())
        })
        .collect()
}

fn write_rawld(out: &Out, prefix: &str, recs: &[Vec<u8>]) {
    let (mut idx, mut dat) = (Vec::new(), Vec::new());
    for r in recs {
        le32(&mut idx, dat.len() as u32);
        le16(&mut idx, r.len() as u32);
        dat.extend_from_slice(r);
    }
    out.write(&format!("{prefix}.idx"), &idx);
    out.write(&format!("{prefix}.dat"), &dat);
}

fn write_zld(out: &Out, prefix: &str, recs: &[(Vec<u8>, Vec<u8>)], per_block: usize, comp: Comp) {
    let (mut idx, mut dat, mut zdx, mut zdt) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (b, chunk) in recs.chunks(per_block).enumerate() {
        let mut block = Vec::new();
        le32(&mut block, chunk.len() as u32);
        let mut at = 4 + 8 * chunk.len();
        for (_, data) in chunk {
            le32(&mut block, at as u32);
            le32(&mut block, data.len() as u32);
            at += data.len();
        }
        for (_, data) in chunk {
            block.extend_from_slice(data);
        }
        let c = compress(comp, &block);
        le32(&mut zdx, zdt.len() as u32);
        le32(&mut zdx, c.len() as u32);
        zdt.extend_from_slice(&c);
        for (e, (key, _)) in chunk.iter().enumerate() {
            let mut rec = key.clone();
            le32(&mut rec, b as u32);
            le32(&mut rec, e as u32);
            le32(&mut idx, dat.len() as u32);
            le32(&mut idx, rec.len() as u32);
            dat.extend_from_slice(&rec);
        }
    }
    out.write(&format!("{prefix}.idx"), &idx);
    out.write(&format!("{prefix}.dat"), &dat);
    out.write(&format!("{prefix}.zdx"), &zdx);
    out.write(&format!("{prefix}.zdt"), &zdt);
}

/// A dictionary key as a number: `00430\` or `00430\r` gives 430.
fn key_number(rec_key: &[u8]) -> Option<u32> {
    let digits: String = rec_key
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .map(|&b| b as char)
        .collect();
    digits.parse().ok()
}

// ------------------------------------------------------------------ real modules, trimmed

const NOTE: &str = "FixtureNote=Trimmed excerpt of the module for the jsword-rs tests. Not the whole text. See THIRD-PARTY-NOTICES.md.";

/// Copy a module's configuration and add a note. The Berean Standard Bible is public domain but its
/// authors ask that derivative works which vary from the official text do not use the Berean name, so
/// the excerpt gets another id, folder and description (its notes still credit the source).
fn copy_conf(real: &Path, out: &Out, file: &str, id: &str) -> String {
    let mut text = String::from_utf8(std::fs::read(real.join("mods.d").join(file)).unwrap())
        .expect("conf is UTF-8");
    if id == "FxEnglish" {
        text = text
            .replace("[BSB]", "[FxEnglish]")
            .replace(
                "DataPath=./modules/texts/ztext/bsb/",
                "DataPath=./modules/texts/ztext/fxenglish/",
            )
            .replace(
                "Description=Berean Standard Bible",
                "Description=Excerpt of a public-domain English Bible (test fixture)",
            );
        assert!(
            text.contains("[FxEnglish]")
                && text.contains("fxenglish/")
                && text.contains("test fixture")
        );
    }
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(NOTE);
    text.push('\n');
    let name = if id == "FxEnglish" {
        "fxenglish.conf"
    } else {
        file
    };
    out.write(&format!("mods.d/{name}"), text.as_bytes());
    text
}

struct Real<'a> {
    root: &'a Path,
    storage: Arc<dyn jsword_rs::storage::Storage>,
}

impl Real<'_> {
    fn module(&self, id: &str) -> Module {
        let infos = supported(discover(self.storage.as_ref()).unwrap());
        let info = infos
            .iter()
            .find(|i| i.id() == id)
            .unwrap_or_else(|| panic!("{id} not in the real module root"));
        Module::open(self.storage.clone(), info).unwrap()
    }
}

/// (conf file, module id, (book, chapters) kept)
type Job<'a> = (&'a str, &'a str, &'a [(&'a str, &'a [u32])]);

fn trimmed_bibles(real: &Real<'_>, out: &Out) {
    let jobs: &[Job<'_>] = &[
        (
            "asv.conf",
            "ASV",
            &[
                ("Gen", &[1, 3]),
                ("Ps", &[23]),
                ("Isa", &[53]),
                ("Obad", &[1]),
                ("Mal", &[4]),
                ("Matt", &[5]),
                ("John", &[1, 3]),
                ("3John", &[1]),
                ("Rev", &[22]),
            ],
        ),
        (
            "bsb.conf",
            "FxEnglish",
            &[
                ("Gen", &[1]),
                ("Josh", &[18, 19]),
                ("Ps", &[23]),
                ("John", &[3]),
                ("Rev", &[22]),
            ],
        ),
        (
            "oshb.conf",
            "OSHB",
            &[
                ("Gen", &[1]),
                ("Ps", &[3, 23]),
                ("Isa", &[53]),
                ("Joel", &[4]),
                ("Mal", &[3]),
            ],
        ),
        (
            "tisch.conf",
            "Tisch",
            &[("Mark", &[16]), ("John", &[1]), ("Jude", &[1])],
        ),
        (
            "tsk.conf",
            "TSK",
            &[("Gen", &[1]), ("Ps", &[23]), ("John", &[3])],
        ),
    ];
    for (file, id, sel) in jobs {
        let conf = copy_conf(real.root, out, file, id);
        let m = real.module(if *id == "FxEnglish" { "BSB" } else { id });
        let e = pick(&m, sel);
        let dir = data_path(&conf);
        let block = match conf
            .lines()
            .find_map(|l| l.strip_prefix("BlockType="))
            .map(str::trim)
        {
            Some("VERSE") => 'v',
            Some("CHAPTER") => 'c',
            _ => 'b',
        };
        write_zverse(out, &dir, m.versification(), &e, block, false, Comp::Zip);
        println!("{id}: {} entries", e.len());
    }
}

fn trimmed_lexicons(real: &Real<'_>, out: &Out) {
    // Strong's numbers that the kept verses use, plus the module's first entries
    let greek = [
        1, 2, 3, 25, 26, 746, 1722, 2316, 3056, 3588, 5547, 2222, 5457,
    ];
    let hebrew = [
        1, 2, 3, 430, 776, 853, 1254, 3068, 7225, 7462, 8064, 2896, 6944,
    ];

    let conf = copy_conf(real.root, out, "strongsgreek.conf", "StrongsGreek");
    let prefix = data_path(&conf);
    let all = read_zld(
        &real.root.join("modules"),
        prefix.strip_prefix("modules/").unwrap(),
    );
    let kept: Vec<_> = all
        .into_iter()
        .enumerate()
        .filter(|(i, (k, _))| *i == 0 || key_number(k).is_some_and(|n| greek.contains(&n)))
        .map(|(_, r)| r)
        .collect();
    println!("StrongsGreek: {} entries", kept.len());
    write_zld(out, &prefix, &kept, 6, Comp::Zip);

    let conf = copy_conf(real.root, out, "strongshebrew.conf", "StrongsHebrew");
    let prefix = data_path(&conf);
    let all = read_rawld(
        &real.root.join("modules"),
        prefix.strip_prefix("modules/").unwrap(),
    );
    let kept: Vec<_> = all
        .into_iter()
        .enumerate()
        .filter(|(i, r)| *i == 0 || key_number(r).is_some_and(|n| hebrew.contains(&n)))
        .map(|(_, r)| r)
        .collect();
    println!("StrongsHebrew: {} entries", kept.len());
    write_rawld(out, &prefix, &kept);
}

// ------------------------------------------------------------------ synthetic modules

const LATIN: [&str; 14] = [
    "verbum", "lumen", "terra", "caelum", "aqua", "vita", "pax", "nox", "dies", "mons", "via",
    "ventus", "stella", "fons",
];
const HEBREW: [&str; 8] = ["אֱלֹהִים", "שָׁלוֹם", "אֶרֶץ", "מַיִם", "אוֹר", "יוֹם", "לֵב", "דֶּרֶךְ"];
const GREEK: [&str; 10] = [
    "λόγος",
    "ἀρχῇ",
    "θεός",
    "φῶς",
    "ζωή",
    "κόσμος",
    "ἀλήθεια",
    "πνεῦμα",
    "ὕδωρ",
    "ἡμέρα",
];

fn seed(book: &str, c: u32, v: u32) -> usize {
    book.bytes()
        .fold(7usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize))
        .wrapping_add(c as usize * 131 + v as usize * 17)
}

/// Invented OSIS with words, Strong's numbers and morphology. Every few verses add a different
/// element so that the parser meets notes, quotes, poetry and added words.
fn osis_text(book: &str, c: u32, v: u32) -> Vec<u8> {
    osis_words(book, c, v, &GREEK, "robinson:N-NSM", "G")
}

/// The same with Hebrew words, Strong's H-numbers and Hebrew morphology.
fn osis_hebrew(book: &str, c: u32, v: u32) -> Vec<u8> {
    osis_words(book, c, v, &HEBREW, "oshm:HNcmsa", "H")
}

fn osis_words(
    book: &str,
    c: u32,
    v: u32,
    vocabulary: &[&str],
    morph: &str,
    prefix: &str,
) -> Vec<u8> {
    if c == 0 {
        return format!("<p>Synthetic introduction to {book}. Invented text.</p>").into_bytes();
    }
    if v == 0 {
        return format!("<title type=\"chapter\">Synthetic {book} {c}</title>").into_bytes();
    }
    let s = seed(book, c, v);
    let n = 4 + s % 5;
    let mut out = String::new();
    for k in 0..n {
        let w = vocabulary[(s + k) % vocabulary.len()];
        out.push_str(&format!(
            "<w lemma=\"strong:{prefix}{:04}\" morph=\"{morph}\">{w}</w> ",
            1 + (s + k * 7) % 900
        ));
    }
    match v % 7 {
        2 => out.push_str("<note n=\"a\" type=\"study\">An invented note.</note> "),
        3 => out = format!("<q who=\"Jesus\" marker=\"\">{}</q> ", out.trim_end()),
        4 => out.push_str("<transChange type=\"added\">added</transChange> "),
        5 => {
            out = format!(
                "<lg><l>{}</l><l level=\"2\">second line</l></lg>",
                out.trim_end()
            );
        }
        _ => {}
    }
    if c == 1 && v == 5 {
        // a verse that is not well-formed XML, which JSword repairs and the Rust reader warns about
        out.push_str("<w lemma=\"strong:0001\">unclosed");
    }
    out.into_bytes()
}

/// Invented Latin plain text with accents (UTF-8).
fn plain_text(book: &str, c: u32, v: u32) -> Vec<u8> {
    let s = seed(book, c, v);
    let words: Vec<&str> = (0..3 + s % 4)
        .map(|k| LATIN[(s + k * 3) % LATIN.len()])
        .collect();
    format!("{} é {c}:{v} ö", words.join(" ")).into_bytes()
}

/// Invented text in Windows-1252: curly quotes, an em dash, accented letters, the euro sign.
fn cp1252_text(book: &str, c: u32, v: u32) -> Vec<u8> {
    let s = seed(book, c, v);
    let mut b = vec![0x93];
    b.extend_from_slice(LATIN[s % LATIN.len()].as_bytes());
    b.extend_from_slice(&[0x94, b' ', 0x97, b' ', 0xE9, 0xF1, b' ', 0x80, b'5', b' ']);
    b.extend_from_slice(LATIN[(s + 5) % LATIN.len()].as_bytes());
    b
}

fn synthetic(
    out: &Out,
    text: fn(&str, u32, u32) -> Vec<u8>,
    id: &str,
    v11n: &str,
    sel: &[(&str, &[u32])],
) -> (Entries, &'static Versification) {
    let _ = id;
    let v = Versification::by_name(v11n).unwrap();
    let mut e = Entries::new();
    for (book, chapters) in sel {
        let mut cs = vec![0];
        cs.extend_from_slice(chapters);
        for c in cs {
            for vs in 0..=v.last_verse(book, c) {
                let o = v.ordinal(book, c, vs);
                // some verses are empty on purpose
                if (c + vs) % 9 == 8 && c > 0 && vs > 0 {
                    continue;
                }
                e.insert(o, text(book, c, vs));
            }
        }
    }
    let _ = out;
    (e, v)
}

fn synthetic_modules(out: &Out) {
    const HEADER: &str = "Description=Synthetic test module. Invented text for jsword-rs, not taken from any Bible.\nDistributionLicense=Public Domain\nLang=la\n";

    // NRSV numbering, chapter blocks, ZIP, OSIS with Strong's numbers
    let conf = format!("[SynNRSV]\n{HEADER}DataPath=./modules/texts/ztext/synnrsv/\nModDrv=zText\nSourceType=OSIS\nEncoding=UTF-8\nCompressType=ZIP\nBlockType=CHAPTER\nVersification=NRSV\nGlobalOptionFilter=OSISStrongs\nGlobalOptionFilter=OSISMorph\nFeature=StrongsNumbers\n");
    out.write("mods.d/synnrsv.conf", conf.as_bytes());
    let (e, v) = synthetic(
        out,
        osis_text,
        "SynNRSV",
        "NRSV",
        &[
            ("John", &[1]),
            ("Jude", &[1]),
            ("3John", &[1]),
            ("Rev", &[12]),
        ],
    );
    write_zverse(out, &data_path(&conf), v, &e, 'c', false, Comp::Zip);

    // LZSS (the default when CompressType is missing), one block per verse, Vulgate numbering, plain text
    let conf = format!("[SynLzss]\n{HEADER}DataPath=./modules/texts/ztext/synlzss/\nModDrv=zText\nEncoding=UTF-8\nBlockType=VERSE\nVersification=Vulg\n");
    out.write("mods.d/synlzss.conf", conf.as_bytes());
    let (e, v) = synthetic(
        out,
        plain_text,
        "SynLzss",
        "Vulg",
        &[("Gen", &[1]), ("Ps", &[22]), ("Matt", &[1])],
    );
    write_zverse(out, &data_path(&conf), v, &e, 'v', false, Comp::Lzss);

    // Masoretic numbering with Hebrew words, book blocks, and empty New Testament files as some real
    // Old Testament modules have them
    let conf = format!("[SynMT]\n{HEADER}DataPath=./modules/texts/ztext/synmt/\nModDrv=zText\nSourceType=OSIS\nEncoding=UTF-8\nCompressType=ZIP\nBlockType=BOOK\nVersification=MT\nGlobalOptionFilter=OSISStrongs\nGlobalOptionFilter=OSISMorph\nGlobalOptionFilter=UTF8HebrewPoints\nFeature=StrongsNumbers\n");
    let conf = conf.replace("Lang=la", "Lang=hbo");
    out.write("mods.d/synmt.conf", conf.as_bytes());
    let (e, v) = synthetic(
        out,
        osis_hebrew,
        "SynMT",
        "MT",
        &[("Gen", &[1]), ("Ps", &[3]), ("Joel", &[4]), ("Mal", &[3])],
    );
    let dir = data_path(&conf);
    write_zverse(out, &dir, v, &e, 'b', false, Comp::Zip);
    out.write(&format!("{dir}/nt.bzs"), b"");
    out.write(&format!("{dir}/nt.bzv"), &[0u8; 10]);
    out.write(&format!("{dir}/nt.bzz"), b"");

    // zText4 (4-byte sizes), book blocks, Luther numbering
    let conf = format!("[SynWide]\n{HEADER}DataPath=./modules/texts/ztext/synwide/\nModDrv=zText4\nSourceType=OSIS\nEncoding=UTF-8\nCompressType=ZIP\nBlockType=BOOK\nVersification=Luther\n");
    out.write("mods.d/synwide.conf", conf.as_bytes());
    let (e, v) = synthetic(
        out,
        osis_text,
        "SynWide",
        "Luther",
        &[("Gen", &[1]), ("Mal", &[3]), ("Rom", &[1])],
    );
    write_zverse(out, &data_path(&conf), v, &e, 'b', true, Comp::Zip);

    // RawText in Windows-1252 (no Encoding key)
    let conf = format!("[SynRaw]\n{HEADER}DataPath=./modules/texts/rawtext/synraw/\nModDrv=RawText\nVersification=KJV\n");
    out.write("mods.d/synraw.conf", conf.as_bytes());
    let (e, v) = synthetic(
        out,
        cp1252_text,
        "SynRaw",
        "KJV",
        &[("Gen", &[1]), ("Ps", &[117]), ("Rev", &[22])],
    );
    write_raw(out, &data_path(&conf), v, &e, 2);

    // zLD dictionary: plain keys, many small blocks, LZSS, link entries
    let conf = format!("[SynDict]\n{HEADER}DataPath=./modules/lexdict/zld/syndict/dict\nModDrv=zLD\nSourceType=ThML\nEncoding=UTF-8\nCompressType=LZSS\n");
    out.write("mods.d/syndict.conf", conf.as_bytes());
    let mut recs: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for (i, w) in [
        "ABYSSUS", "AQUA", "CAELUM", "DIES", "FONS", "LUMEN", "MONS", "NOX", "PAX", "STELLA",
        "TERRA", "VENTUS", "VERBUM", "VIA", "VITA",
    ]
    .iter()
    .enumerate()
    {
        let text = if *w == "LUMEN" {
            // a link entry
            "<entryFree n=\"link\">\n@LINK STELLA\0".to_string()
        } else {
            format!("<entryFree n=\"{i}\">\n<orth>{}</orth> Invented definition number {i}. Lines: {}.\0", w.to_lowercase(), LATIN[i % LATIN.len()])
        };
        recs.push((format!("{w}\r\n").into_bytes(), text.into_bytes()));
    }
    write_zld(out, &data_path(&conf), &recs, 4, Comp::Lzss);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: make_fixtures <real-module-root> <fixtures-root>");
        std::process::exit(2);
    }
    let real_root = PathBuf::from(&args[1]);
    let out = Out {
        root: PathBuf::from(&args[2]),
    };
    for part in ["mods.d", "modules"] {
        let _ = std::fs::remove_dir_all(out.root.join(part));
    }
    let real = Real {
        root: &real_root,
        storage: Arc::new(FsStorage::new(&real_root)),
    };
    trimmed_bibles(&real, &out);
    trimmed_lexicons(&real, &out);
    synthetic_modules(&out);
}
