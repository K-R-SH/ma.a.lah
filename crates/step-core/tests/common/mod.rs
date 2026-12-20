#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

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
