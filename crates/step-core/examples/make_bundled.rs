//! Build the folder the installer carries the included modules in.
//!
//! ```text
//! cargo run -p step-core --example make_bundled -- <module root> <out folder> ID[:required] ...
//! ```
//!
//! `<module root>` is a SWORD module folder (with `mods.d` and `modules`) that holds the complete
//! modules. They are kept outside the repository. The files of each named module are copied into
//! `<out folder>` with the same layout, and `bundled.json` is written with their checksums. Files from
//! an earlier run in `<out folder>` are removed first.
//! Mark a module `:required` when the app cannot work without it (the Strong's lexicons).

#![allow(
    clippy::indexing_slicing,
    clippy::let_underscore_must_use,
    clippy::unwrap_used,
    reason = "a developer tool that writes test fixtures; stopping on the first fault is right"
)]

use std::path::{Path, PathBuf};
use std::process::exit;

use jsword_rs::module::discover;
use jsword_rs::storage::FsStorage;
use step_core::bundled::{self, BundledModule, Manifest, MANIFEST_FILE};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("usage: make_bundled <module root> <out folder> ID[:required] ...");
        exit(2);
    }
    let (source, out) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]));
    let infos = discover(&FsStorage::new(&source))
        .unwrap_or_else(|e| fail(&format!("cannot read {}: {e}", source.display())));

    // Clear what an earlier run wrote, and nothing else (the folder also holds a README).
    for old in ["mods.d", "modules", MANIFEST_FILE] {
        let path = out.join(old);
        let _ = if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
    }
    std::fs::create_dir_all(&out)
        .unwrap_or_else(|e| fail(&format!("cannot create {}: {e}", out.display())));
    let mut modules = Vec::new();
    for spec in &args[2..] {
        let (id, required) = match spec.strip_suffix(":required") {
            Some(id) => (id, true),
            None => (spec.as_str(), false),
        };
        let info = infos
            .iter()
            .find(|i| i.id() == id)
            .unwrap_or_else(|| fail(&format!("no module {id} in {}", source.display())));
        let files = bundled::module_files(&source, &info.conf_path, &info.conf)
            .unwrap_or_else(|e| fail(&e.message));
        if files.data.is_empty() {
            fail(&format!("module {id} has no data files"));
        }
        for rel in files.all() {
            let to = out.join(rel);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::copy(source.join(rel), &to)
                .unwrap_or_else(|e| fail(&format!("copy {rel}: {e}")));
        }
        let sha256 = bundled::digest(&out, &files).unwrap_or_else(|e| fail(&e.message));
        println!("{id}: {} files, sha256 {sha256}", files.data.len() + 1);
        modules.push(BundledModule {
            id: id.to_owned(),
            required,
            sha256,
        });
    }
    let manifest = Manifest {
        version: 1,
        modules,
    };
    write(
        &out.join(MANIFEST_FILE),
        &serde_json::to_string_pretty(&manifest).unwrap(),
    );
}

fn write(path: &Path, text: &str) {
    std::fs::write(path, format!("{text}\n"))
        .unwrap_or_else(|e| fail(&format!("write {}: {e}", path.display())));
}

fn fail(msg: &str) -> ! {
    eprintln!("make_bundled: {msg}");
    exit(1);
}
