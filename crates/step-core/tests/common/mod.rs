#![allow(dead_code)]
#![allow(
    clippy::allow_attributes_without_reason,
    clippy::cast_possible_truncation,
    clippy::panic,
    clippy::unwrap_in_result,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use flate2::write::GzEncoder;
use step_core::repository::Response;
use step_core::{Error, ErrorCode, Fetch, Result};

use jsword_rs::module::discover;
use jsword_rs::storage::FsStorage;
use step_core::bundled::{self, BundledModule, Manifest};

pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../jsword-rs/tests/fixtures")
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// Copy the files of the named fixture modules into `dest` (a module root).
pub fn copy_modules(dest: &Path, ids: &[&str]) {
    let infos = discover(&FsStorage::new(fixtures())).unwrap();
    for id in ids {
        let info = infos
            .iter()
            .find(|i| i.id() == *id)
            .unwrap_or_else(|| panic!("no fixture {id}"));
        let files = bundled::module_files(&fixtures(), &info.conf_path, &info.conf).unwrap();
        for rel in files.all() {
            let to = dest.join(rel);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(fixtures().join(rel), to).unwrap();
        }
    }
}

/// Build a folder like the installer's resource folder: the named modules plus `bundled.json`.
/// The ids in `required` are marked required.
pub fn make_bundled(dir: &Path, ids: &[&str], required: &[&str]) {
    copy_modules(dir, ids);
    let infos = discover(&FsStorage::new(dir)).unwrap();
    let modules = ids
        .iter()
        .map(|id| {
            let info = infos.iter().find(|i| i.id() == *id).unwrap();
            let files = bundled::module_files(dir, &info.conf_path, &info.conf).unwrap();
            BundledModule {
                id: (*id).to_owned(),
                required: required.contains(id),
                sha256: bundled::digest(dir, &files).unwrap(),
            }
        })
        .collect();
    let m = Manifest {
        version: 1,
        modules,
    };
    fs::write(
        dir.join("bundled.json"),
        serde_json::to_vec_pretty(&m).unwrap(),
    )
    .unwrap();
}

/// All files under `dir`, relative, sorted.
pub fn files_under(dir: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        for e in fs::read_dir(dir).unwrap() {
            let e = e.unwrap();
            if e.file_type().unwrap().is_dir() {
                walk(base, &e.path(), out);
            } else {
                out.push(
                    e.path()
                        .strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    let mut v = Vec::new();
    if dir.exists() {
        walk(dir, dir, &mut v);
    }
    v.sort();
    v
}

/// A zip file written by hand, so a test controls every entry name and type. Entries are stored,
/// not compressed.
#[derive(Default)]
pub struct ZipBuilder {
    out: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

impl ZipBuilder {
    pub fn new() -> ZipBuilder {
        ZipBuilder::default()
    }

    /// `unix_mode` is the full `st_mode`, for example `0o100644` or `0o120777` for a symbolic link.
    fn entry(&mut self, name: &str, data: &[u8], unix_mode: u32) {
        let crc = crc32(data);
        let offset = self.out.len() as u32;
        let le32 = |v: u32| v.to_le_bytes();
        let le16 = |v: u16| v.to_le_bytes();
        // Local header
        self.out.extend_from_slice(&le32(0x0403_4b50));
        self.out.extend_from_slice(&le16(20));
        self.out.extend_from_slice(&le16(0));
        self.out.extend_from_slice(&le16(0)); // stored
        self.out.extend_from_slice(&le32(0)); // time and date
        self.out.extend_from_slice(&le32(crc));
        self.out.extend_from_slice(&le32(data.len() as u32));
        self.out.extend_from_slice(&le32(data.len() as u32));
        self.out.extend_from_slice(&le16(name.len() as u16));
        self.out.extend_from_slice(&le16(0));
        self.out.extend_from_slice(name.as_bytes());
        self.out.extend_from_slice(data);
        // Central directory header
        let c = &mut self.central;
        c.extend_from_slice(&le32(0x0201_4b50));
        c.extend_from_slice(&le16(0x031E)); // made by Unix
        c.extend_from_slice(&le16(20));
        c.extend_from_slice(&le16(0));
        c.extend_from_slice(&le16(0));
        c.extend_from_slice(&le32(0));
        c.extend_from_slice(&le32(crc));
        c.extend_from_slice(&le32(data.len() as u32));
        c.extend_from_slice(&le32(data.len() as u32));
        c.extend_from_slice(&le16(name.len() as u16));
        c.extend_from_slice(&le16(0));
        c.extend_from_slice(&le16(0));
        c.extend_from_slice(&le16(0));
        c.extend_from_slice(&le16(0));
        c.extend_from_slice(&le32(unix_mode << 16));
        c.extend_from_slice(&le32(offset));
        c.extend_from_slice(name.as_bytes());
        self.count += 1;
    }

    pub fn file(mut self, name: &str, data: &[u8]) -> ZipBuilder {
        self.entry(name, data, 0o100_644);
        self
    }

    pub fn symlink(mut self, name: &str, target: &str) -> ZipBuilder {
        self.entry(name, target.as_bytes(), 0o120_777);
        self
    }

    /// Add every file of `files` (relative paths under `root`) as `<prefix><path>`.
    pub fn tree(mut self, prefix: &str, root: &Path, files: &[&str]) -> ZipBuilder {
        for rel in files {
            let data = fs::read(root.join(rel)).unwrap();
            self = self.file(&format!("{prefix}{rel}"), &data);
        }
        self
    }

    pub fn finish(self) -> Vec<u8> {
        let mut out = self.out;
        let dir_start = out.len() as u32;
        let dir_len = self.central.len() as u32;
        out.extend_from_slice(&self.central);
        out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&self.count.to_le_bytes());
        out.extend_from_slice(&self.count.to_le_bytes());
        out.extend_from_slice(&dir_len.to_le_bytes());
        out.extend_from_slice(&dir_start.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }
}

/// The relative files of the named fixture modules.
pub fn module_file_list(ids: &[&str]) -> Vec<String> {
    let infos = discover(&FsStorage::new(fixtures())).unwrap();
    let mut all = Vec::new();
    for id in ids {
        let info = infos.iter().find(|i| i.id() == *id).unwrap();
        let files = bundled::module_files(&fixtures(), &info.conf_path, &info.conf).unwrap();
        all.extend(files.all().into_iter().map(str::to_owned));
    }
    all
}

/// Answers from memory and records what was asked for.
#[derive(Default)]
pub struct FakeFetch {
    pub files: Mutex<HashMap<String, Vec<u8>>>,
    pub asked: Mutex<Vec<String>>,
    /// Run once while the next request is under way.
    pub during: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl FakeFetch {
    pub fn serve(&self, url: &str, bytes: Vec<u8>) {
        self.files.lock().unwrap().insert(url.to_owned(), bytes);
    }

    pub fn offline(&self) {
        self.files.lock().unwrap().clear();
    }

    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

impl Fetch for FakeFetch {
    fn get(&self, url: &str) -> Result<Response> {
        self.asked.lock().unwrap().push(url.to_owned());
        if let Some(run) = self.during.lock().unwrap().take() {
            run();
        }
        match self.files.lock().unwrap().get(url) {
            Some(b) => Ok(Response {
                length: Some(b.len() as u64),
                body: Box::new(Cursor::new(b.clone())),
            }),
            None => Err(Error::new(ErrorCode::RepositoryUnreachable, "offline")),
        }
    }
}

/// A repository's module list: conf files by their path in the archive.
pub fn tar_gz(files: &[(&str, &str)]) -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());
    for (name, text) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(text.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        tar.append_data(&mut header, name, text.as_bytes()).unwrap();
    }
    let mut gz = GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&tar.into_inner().unwrap()).unwrap();
    gz.finish().unwrap()
}
