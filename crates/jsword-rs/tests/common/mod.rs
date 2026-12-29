//! Shared helpers for the golden tests.
//!
//! The module-reading golden tests run in one of two ways.
//!
//! * By default they read the small modules in `tests/fixtures` (trimmed copies of redistributable
//!   modules, and synthetic ones) and compare with the Java JSword results recorded in
//!   `tests/golden/fixtures`. This needs nothing outside the repository, so CI runs it.
//! * With `JSWORD_RS_MODULES` set to a folder holding `mods.d` and `modules`, they read those
//!   (complete) modules and compare with the results in `tests/golden`. This is the full run
//!   against the real modules, done on a developer's machine.

#![allow(
    clippy::allow_attributes_without_reason,
    reason = "test helpers may panic, and a panic fails the test"
)]
// Each test file uses some of these helpers, not all.
#![allow(dead_code)]

use jsword_rs::storage::FsStorage;
use std::path::PathBuf;

/// True when `JSWORD_RS_MODULES` is set, so the tests use the complete modules.
pub fn full_run() -> bool {
    std::env::var_os("JSWORD_RS_MODULES").is_some()
}

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests")
}

/// The module root the tests read: the folder named by `JSWORD_RS_MODULES`, or the fixtures.
pub fn modules_root() -> PathBuf {
    match std::env::var_os("JSWORD_RS_MODULES") {
        Some(p) => PathBuf::from(p),
        None => {
            let root = manifest().join("fixtures");
            assert!(
                root.join("mods.d").is_dir(),
                "the fixtures are missing: {}",
                root.display()
            );
            root
        }
    }
}

pub fn storage() -> FsStorage {
    FsStorage::new(modules_root())
}

/// A golden file that does not depend on modules (references, mapping).
pub fn golden_path(name: &str) -> PathBuf {
    manifest().join("golden").join(name)
}

/// A golden file recorded from the modules the tests read (configuration, entries, OSIS structure).
pub fn module_golden_path(name: &str) -> PathBuf {
    if full_run() {
        golden_path(name)
    } else {
        manifest().join("golden/fixtures").join(name)
    }
}

/// How many modules a test must have compared at least: `full` for the real modules, `fixtures` otherwise.
pub fn at_least(full: usize, fixtures: usize) -> usize {
    if full_run() {
        full
    } else {
        fixtures
    }
}
