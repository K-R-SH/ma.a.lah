#![allow(
    clippy::case_sensitive_file_extension_comparisons,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::*;
use step_core::{
    ErrorCode, ImportProgress, ImportStage, Library, Limits, SettingsStore, SkipReason,
};

struct Env {
    tmp: tempfile::TempDir,
    lib: Library,
    root: PathBuf,
}

impl Env {
    fn new() -> Env {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("data/modules");
        let settings = Arc::new(SettingsStore::open(&tmp.path().join("config")).unwrap());
        let lib = Library::new(root.clone(), None, settings);
        Env { tmp, lib, root }
    }

    /// Write a zip to a file next to the library.
    fn zip(&self, name: &str, bytes: Vec<u8>) -> PathBuf {
        let p = self.tmp.path().join("src").join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, bytes).unwrap();
        p
    }

    fn ids(&self) -> Vec<String> {
        self.lib.list().unwrap().into_iter().map(|m| m.id).collect()
    }

    fn files(&self) -> Vec<String> {
        files_under(&self.root)
    }

    /// Everything under the temporary folder except the zips and the library: nothing may appear
    /// there, whatever the archive says.
    fn stray(&self) -> Vec<String> {
        files_under(self.tmp.path())
            .into_iter()
            .filter(|f| {
                !f.starts_with("src/") && !f.starts_with("data/") && !f.starts_with("config/")
            })
            .collect()
    }
}

fn asv_files() -> Vec<String> {
    module_file_list(&["ASV"])
}

fn refs(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

fn asv_zip(prefix: &str) -> Vec<u8> {
    ZipBuilder::new()
        .file(&format!("{prefix}README.txt"), b"hello")
        .tree(prefix, &fixtures(), &refs(&asv_files()))
        .finish()
}

#[test]
fn zip_with_one_module() {
    let env = Env::new();
    let zip = env.zip("asv.zip", asv_zip(""));
    let report = env.lib.import(&zip, |_| {}).unwrap();
    assert_eq!(report.imported, ["ASV"]);
    assert_eq!(report.skipped, Vec::<step_core::Skipped>::new());
    assert_eq!(env.ids(), ["ASV"]);
    // Only the module's files came in, not the README, and nothing is left in staging.
    assert_eq!(env.files(), {
        let mut f = asv_files();
        f.sort();
        f
    });
    assert_eq!(env.stray(), Vec::<String>::new());
}

#[test]
fn zip_with_the_module_inside_a_folder() {
    let env = Env::new();
    let zip = env.zip("asv.zip", asv_zip("ASV-1.0/"));
    let report = env.lib.import(&zip, |_| {}).unwrap();
    assert_eq!(report.imported, ["ASV"]);
}

#[test]
fn imported_module_has_the_same_files_as_the_source() {
    let env = Env::new();
    let zip = env.zip("asv.zip", asv_zip(""));
    env.lib.import(&zip, |_| {}).unwrap();
    for rel in asv_files() {
        assert_eq!(
            fs::read(env.root.join(&rel)).unwrap(),
            fs::read(fixtures().join(&rel)).unwrap(),
            "{rel}"
        );
    }
}

#[test]
fn folder_with_several_modules() {
    let env = Env::new();
    let src = env.tmp.path().join("src/pack");
    copy_modules(&src.join("inner"), &["ASV", "OSHB", "StrongsGreek"]);
    // A stray file next to the modules is not copied.
    fs::write(src.join("inner/notes.txt"), "x").unwrap();
    let report = env.lib.import(&src, |_| {}).unwrap();
    assert_eq!(report.imported, ["ASV", "OSHB", "StrongsGreek"]);
    assert_eq!(env.ids(), ["ASV", "OSHB", "StrongsGreek"]);
    assert!(!env.files().iter().any(|f| f.contains("notes.txt")));
    // The source is untouched.
    assert!(src.join("inner/mods.d/asv.conf").exists());
}

#[test]
fn progress_ends_complete() {
    let env = Env::new();
    let zip = env.zip("asv.zip", asv_zip(""));
    let mut seen: Vec<ImportProgress> = Vec::new();
    env.lib.import(&zip, |p| seen.push(p)).unwrap();
    assert!(seen.iter().any(|p| p.stage == ImportStage::Reading));
    let last = seen.last().unwrap();
    assert_eq!(
        (last.stage, last.done, last.total),
        (ImportStage::Installing, 1, 1)
    );
}

#[test]
fn already_installed_is_skipped_and_the_rest_imported() {
    let env = Env::new();
    copy_modules(&env.root, &["ASV"]);
    let before = fs::read(env.root.join("mods.d/asv.conf")).unwrap();
    let zip = env.zip(
        "two.zip",
        ZipBuilder::new()
            .tree("", &fixtures(), &refs(&module_file_list(&["ASV", "OSHB"])))
            .finish(),
    );
    let report = env.lib.import(&zip, |_| {}).unwrap();
    assert_eq!(report.imported, ["OSHB"]);
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].id, "ASV");
    assert_eq!(report.skipped[0].reason, SkipReason::AlreadyInstalled);
    assert_eq!(fs::read(env.root.join("mods.d/asv.conf")).unwrap(), before);
}

#[test]
fn only_skipped_modules_is_not_an_error() {
    let env = Env::new();
    copy_modules(&env.root, &["ASV"]);
    let zip = env.zip("asv.zip", asv_zip(""));
    let report = env.lib.import(&zip, |_| {}).unwrap();
    assert_eq!(report.imported, Vec::<String>::new());
    assert_eq!(report.skipped[0].reason, SkipReason::AlreadyInstalled);
}

#[test]
fn unsupported_module_is_skipped() {
    let env = Env::new();
    let zip = env.zip(
        "junk.zip",
        ZipBuilder::new()
            .file("mods.d/junk.conf", b"[Junk]\nDescription=Not a module\n")
            .finish(),
    );
    let report = env.lib.import(&zip, |_| {}).unwrap();
    assert_eq!(report.imported, Vec::<String>::new());
    assert_eq!(report.skipped[0].id, "Junk");
    assert_eq!(report.skipped[0].reason, SkipReason::Unsupported);
    assert_eq!(env.files(), Vec::<String>::new());
}

#[test]
fn files_that_would_replace_existing_ones_are_a_conflict() {
    let env = Env::new();
    copy_modules(&env.root, &["ASV"]);
    // A different id whose data path is ASV's.
    let conf = String::from_utf8(fs::read(fixtures().join("mods.d/asv.conf")).unwrap())
        .unwrap()
        .replacen("[ASV]", "[Twin]", 1);
    let zip = env.zip(
        "twin.zip",
        ZipBuilder::new()
            .file("mods.d/twin.conf", conf.as_bytes())
            .tree(
                "",
                &fixtures(),
                &refs(
                    &asv_files()
                        .into_iter()
                        .filter(|f| !f.ends_with(".conf"))
                        .collect::<Vec<_>>(),
                ),
            )
            .finish(),
    );
    let report = env.lib.import(&zip, |_| {}).unwrap();
    assert_eq!(report.imported, Vec::<String>::new());
    assert_eq!(report.skipped[0].reason, SkipReason::Conflict);
    assert_eq!(env.ids(), ["ASV"]);
}

#[test]
fn module_that_needs_a_key_is_imported_and_marked() {
    let env = Env::new();
    let conf = String::from_utf8(fs::read(fixtures().join("mods.d/asv.conf")).unwrap())
        .unwrap()
        .replacen("[ASV]", "[Locked]", 1)
        + "\nCipherKey=\n";
    let data: Vec<String> = asv_files()
        .into_iter()
        .filter(|f| !f.ends_with(".conf"))
        .collect();
    let zip = env.zip(
        "locked.zip",
        ZipBuilder::new()
            .file("mods.d/locked.conf", conf.as_bytes())
            .tree("", &fixtures(), &refs(&data))
            .finish(),
    );
    let report = env.lib.import(&zip, |_| {}).unwrap();
    assert_eq!(report.imported, ["Locked"]);
    let list = env.lib.list().unwrap();
    assert!(list[0].needs_key);
}

#[test]
fn ordinary_module_does_not_need_a_key() {
    let env = Env::new();
    copy_modules(&env.root, &["ASV"]);
    assert!(!env.lib.list().unwrap()[0].needs_key);
}

fn assert_unchanged_failure(env: &Env, source: &Path, code: ErrorCode, before: &[String]) {
    let e = env.lib.import(source, |_| {}).unwrap_err();
    assert_eq!(e.code, code, "{}", e.message);
    assert_ne!(e.message, "");
    assert_eq!(env.files(), before);
    assert!(env.stray().is_empty(), "{:?}", env.stray());
}

#[test]
fn corrupt_archive_changes_nothing() {
    let env = Env::new();
    copy_modules(&env.root, &["OSHB"]);
    let before = env.files();
    let mut bytes = asv_zip("");
    bytes.truncate(bytes.len() - 40); // cut into the central directory
    let zip = env.zip("cut.zip", bytes);
    assert_unchanged_failure(&env, &zip, ErrorCode::BadArchive, &before);
    let junk = env.zip("junk.zip", b"this is not a zip file".to_vec());
    assert_unchanged_failure(&env, &junk, ErrorCode::BadArchive, &before);
}

#[test]
fn damaged_entry_leaves_no_partial_module() {
    let env = Env::new();
    let mut bytes = asv_zip("");
    // Flip a byte inside the stored conf file; its checksum no longer matches.
    let conf = fs::read(fixtures().join("mods.d/asv.conf")).unwrap();
    let at = bytes.windows(conf.len()).position(|w| w == conf).unwrap();
    bytes[at + conf.len() / 2] ^= 0x01;
    let zip = env.zip("flipped.zip", bytes);
    let e = env.lib.import(&zip, |_| {}).unwrap_err();
    assert!(
        matches!(e.code, ErrorCode::BadArchive | ErrorCode::Module),
        "{e:?}"
    );
    assert_eq!(env.files(), Vec::<String>::new());
    assert_eq!(env.stray(), Vec::<String>::new());
}

#[test]
fn unsafe_names_reject_the_whole_archive() {
    for name in [
        "../evil.txt",
        "mods.d/../../evil.txt",
        "a/../../evil.txt",
        "/etc/evil.txt",
        "C:/evil.txt",
        "mods.d\\..\\evil.txt",
        "modules/NUL",
        "modules/trailing.",
        "./x",
        "a//b",
    ] {
        let env = Env::new();
        copy_modules(&env.root, &["OSHB"]);
        let before = env.files();
        let zip = env.zip(
            "evil.zip",
            ZipBuilder::new()
                .tree("", &fixtures(), &refs(&asv_files()))
                .file(name, b"owned")
                .finish(),
        );
        assert_unchanged_failure(&env, &zip, ErrorCode::UnsafePath, &before);
    }
}

#[test]
fn symbolic_link_entry_is_rejected() {
    let env = Env::new();
    let zip = env.zip(
        "link.zip",
        ZipBuilder::new()
            .tree("", &fixtures(), &refs(&asv_files()))
            .symlink("modules/link", "/etc/passwd")
            .finish(),
    );
    assert_unchanged_failure(&env, &zip, ErrorCode::UnsafePath, &[]);
}

#[cfg(unix)]
#[test]
fn symbolic_link_in_a_folder_is_rejected() {
    let env = Env::new();
    let src = env.tmp.path().join("src/pack");
    copy_modules(&src, &["ASV"]);
    let secret = env.tmp.path().join("src/secret.txt");
    fs::write(&secret, "secret").unwrap();
    std::os::unix::fs::symlink(&secret, src.join("modules/leak")).unwrap();
    assert_unchanged_failure(&env, &src, ErrorCode::UnsafePath, &[]);
}

#[test]
fn names_that_differ_only_in_capitals_are_rejected() {
    let env = Env::new();
    let zip = env.zip(
        "case.zip",
        ZipBuilder::new()
            .tree("", &fixtures(), &refs(&asv_files()))
            .file("MODS.D/x.conf", b"x")
            .file("mods.d/ASV.CONF", b"x")
            .file("mods.d/asv.conf", b"x")
            .finish(),
    );
    assert_unchanged_failure(&env, &zip, ErrorCode::BadArchive, &[]);
}

#[test]
fn archive_over_the_limits_changes_nothing() {
    let env = Env::new();
    let zip = env.zip("asv.zip", asv_zip(""));
    let tight = |limits: Limits| {
        let e = env.lib.import_for_test(&zip, limits).unwrap_err();
        assert_eq!(e.code, ErrorCode::TooLarge, "{}", e.message);
        assert_eq!(env.files(), Vec::<String>::new());
        assert_eq!(env.stray(), Vec::<String>::new());
    };
    tight(Limits {
        entries: 2,
        ..Limits::default()
    });
    tight(Limits {
        file_bytes: 1000,
        ..Limits::default()
    });
    tight(Limits {
        total_bytes: 5000,
        ..Limits::default()
    });
}

#[test]
fn nothing_to_import() {
    let env = Env::new();
    let zip = env.zip(
        "readme.zip",
        ZipBuilder::new().file("README.txt", b"hi").finish(),
    );
    assert_unchanged_failure(&env, &zip, ErrorCode::NoModules, &[]);
    let empty = env.tmp.path().join("src/empty");
    fs::create_dir_all(&empty).unwrap();
    assert_unchanged_failure(&env, &empty, ErrorCode::NoModules, &[]);
    let missing = env.tmp.path().join("src/missing.zip");
    let e = env.lib.import(&missing, |_| {}).unwrap_err();
    assert_eq!(e.code, ErrorCode::Io);
}

#[test]
fn module_without_its_data_is_an_error() {
    let env = Env::new();
    let zip = env.zip(
        "conf-only.zip",
        ZipBuilder::new()
            .tree("", &fixtures(), &["mods.d/asv.conf"])
            .finish(),
    );
    assert_unchanged_failure(&env, &zip, ErrorCode::Module, &[]);
}

#[test]
fn imported_module_can_be_removed_again() {
    let env = Env::new();
    copy_modules(&env.root, &["OSHB"]);
    let zip = env.zip("asv.zip", asv_zip(""));
    env.lib.import(&zip, |_| {}).unwrap();
    env.lib.remove("ASV").unwrap();
    assert_eq!(env.ids(), ["OSHB"]);
}
