//! Shared helpers for the golden tests.
//!
//! Golden tests read real SWORD modules from the folder named by the environment variable
//! `JSWORD_RS_MODULES` (a folder holding `mods.d` and `modules`). Without it they print a
//! note and pass, so a plain `cargo test` works without any module files. CI that wants
//! parity sets the variable and fails if nothing ran (`JSWORD_RS_REQUIRE_GOLDEN=1`).

use jsword_rs::storage::FsStorage;
use std::path::PathBuf;

pub fn modules_root() -> Option<PathBuf> {
    match std::env::var_os("JSWORD_RS_MODULES") {
        Some(p) => Some(PathBuf::from(p)),
        None => {
            if std::env::var_os("JSWORD_RS_REQUIRE_GOLDEN").is_some() {
                panic!("JSWORD_RS_REQUIRE_GOLDEN is set but JSWORD_RS_MODULES is not");
            }
            eprintln!("skipped: set JSWORD_RS_MODULES to a folder with mods.d and modules to run the golden tests");
            None
        }
    }
}

pub fn storage() -> Option<FsStorage> {
    modules_root().map(FsStorage::new)
}

pub fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(name)
}
