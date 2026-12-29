#![allow(
    clippy::assertions_on_result_states,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::sync::Arc;

use common::*;
use step_core::{ErrorCode, Library, ModuleKind, SettingsStore};

const BUNDLE: [&str; 3] = ["ASV", "StrongsGreek", "StrongsHebrew"];
const REQUIRED: [&str; 2] = ["StrongsGreek", "StrongsHebrew"];

struct Env {
    _tmp: tempfile::TempDir,
    root: std::path::PathBuf,
    config: std::path::PathBuf,
    bundled: std::path::PathBuf,
}

impl Env {
    fn new() -> Env {
        let tmp = tempfile::tempdir().unwrap();
        let bundled = tmp.path().join("bundled");
        make_bundled(&bundled, &BUNDLE, &REQUIRED);
        Env {
            root: tmp.path().join("data/modules"),
            config: tmp.path().join("config"),
            bundled,
            _tmp: tmp,
        }
    }
    /// What the shell does at each start.
    fn start(&self) -> Library {
        let settings = Arc::new(SettingsStore::open(&self.config).unwrap());
        Library::new(self.root.clone(), Some(self.bundled.clone()), settings)
    }
}

#[test]
fn first_start_installs_the_included_modules() {
    let env = Env::new();
    let lib = env.start();
    let mut seen = Vec::new();
    let done = lib
        .install_bundled(|p| seen.push((p.module, p.index, p.total)))
        .unwrap();
    assert_eq!(done.len(), 3);
    assert_eq!(seen.len(), 3);
    assert!(seen.iter().all(|(_, _, t)| *t == 3));

    let list = lib.list().unwrap();
    let ids: Vec<_> = list.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["ASV", "StrongsGreek", "StrongsHebrew"]);
    assert!(list.iter().all(|m| m.included));
    let asv = &list[0];
    assert_eq!(asv.kind, ModuleKind::Bible);
    assert_eq!(asv.language, "en");
    assert_eq!(asv.licence.as_deref(), Some("Public Domain"));
    assert!(asv.size_bytes > 0);
    assert_eq!(list[1].kind, ModuleKind::Lexicon);
    assert!(list[1].required && !list[1].can_remove);
    // Nothing is left in staging.
    assert!(!env.root.join(".staging").exists());
}

#[test]
fn a_second_start_installs_nothing() {
    let env = Env::new();
    env.start().install_bundled(|_| {}).unwrap();
    assert_eq!(
        env.start().install_bundled(|_| {}).unwrap(),
        Vec::<String>::new()
    );
}

#[test]
fn an_interrupted_install_is_finished_at_the_next_start() {
    let env = Env::new();
    // Leftovers of a crash: a staging folder, and data files moved in before the conf file.
    std::fs::create_dir_all(env.root.join(".staging/ASV/mods.d")).unwrap();
    std::fs::write(env.root.join(".staging/ASV/mods.d/asv.conf"), "partial").unwrap();
    copy_modules(&env.root, &["ASV"]);
    std::fs::remove_file(env.root.join("mods.d/asv.conf")).unwrap();

    let lib = env.start();
    assert!(
        lib.list().unwrap().is_empty(),
        "no conf file means no module"
    );
    lib.install_bundled(|_| {}).unwrap();
    let list = lib.list().unwrap();
    assert!(list.iter().any(|m| m.id == "ASV"));
    assert!(!env.root.join(".staging").exists());
}

#[test]
fn a_module_that_does_not_match_its_checksum_is_not_installed() {
    let env = Env::new();
    let conf = env.bundled.join("mods.d/asv.conf");
    let mut text = std::fs::read_to_string(&conf).unwrap();
    text.push_str("\nTampered=yes\n");
    std::fs::write(&conf, text).unwrap();

    let lib = env.start();
    let e = lib.install_bundled(|_| {}).unwrap_err();
    assert_eq!(e.code, ErrorCode::Bundled);
    // The other two are still installed, and ASV left nothing behind.
    let ids: Vec<_> = lib.list().unwrap().into_iter().map(|m| m.id).collect();
    assert_eq!(ids, ["StrongsGreek", "StrongsHebrew"]);
    assert!(
        files_under(&env.root).iter().all(|p| !p.contains("asv")),
        "{:?}",
        files_under(&env.root)
    );
}

#[test]
fn removing_a_bible_deletes_every_file_and_it_is_not_installed_again() {
    let env = Env::new();
    let lib = env.start();
    lib.install_bundled(|_| {}).unwrap();
    copy_modules(&env.root, &["FxEnglish"]);
    assert_eq!(lib.list().unwrap().len(), 4);

    lib.remove("ASV").unwrap();
    let ids: Vec<_> = lib.list().unwrap().into_iter().map(|m| m.id).collect();
    assert_eq!(ids, ["FxEnglish", "StrongsGreek", "StrongsHebrew"]);
    assert!(
        files_under(&env.root).iter().all(|p| !p.contains("asv")),
        "{:?}",
        files_under(&env.root)
    );
    assert!(
        !env.root.join("modules/texts/ztext/asv").exists(),
        "empty folder left behind"
    );

    // Restart: the removed included Bible stays removed.
    let lib = env.start();
    assert_eq!(lib.install_bundled(|_| {}).unwrap(), Vec::<String>::new());
    assert!(lib.list().unwrap().iter().all(|m| m.id != "ASV"));
}

#[test]
fn removing_a_lexicon_removes_only_its_own_files() {
    let env = Env::new();
    let lib = env.start();
    lib.install_bundled(|_| {}).unwrap();
    // A lexicon that is not required (what a user could add later).
    copy_modules(&env.root, &["SynDict"]);
    let before = files_under(&env.root);
    lib.remove("SynDict").unwrap();
    let after = files_under(&env.root);
    assert!(after.iter().all(|p| !p.contains("syndict")));
    assert_eq!(
        after.len() + before.iter().filter(|p| p.contains("syndict")).count(),
        before.len()
    );
}

#[test]
fn a_required_lexicon_cannot_be_removed() {
    let env = Env::new();
    let lib = env.start();
    lib.install_bundled(|_| {}).unwrap();
    let before = files_under(&env.root);

    let row = lib
        .list()
        .unwrap()
        .into_iter()
        .find(|m| m.id == "StrongsGreek")
        .unwrap();
    assert!(!row.can_remove);
    assert_eq!(row.remove_block.unwrap().message, "Required by the app");

    let e = lib.remove("StrongsGreek").unwrap_err();
    assert_eq!(e.code, ErrorCode::RequiredModule);
    assert_eq!(files_under(&env.root), before);
}

#[test]
fn the_strongs_lexicons_are_required_even_without_a_manifest() {
    let env = Env::new();
    copy_modules(&env.root, &["ASV", "StrongsGreek"]);
    let settings = Arc::new(SettingsStore::open(&env.config).unwrap());
    let lib = Library::new(env.root.clone(), None, settings);
    assert_eq!(
        lib.remove("StrongsGreek").unwrap_err().code,
        ErrorCode::RequiredModule
    );
}

#[test]
fn the_last_bible_cannot_be_removed() {
    let env = Env::new();
    let lib = env.start();
    lib.install_bundled(|_| {}).unwrap();
    let before = files_under(&env.root);

    let row = lib
        .list()
        .unwrap()
        .into_iter()
        .find(|m| m.id == "ASV")
        .unwrap();
    assert!(!row.can_remove);
    assert_eq!(
        row.remove_block.unwrap().message,
        "The app needs at least one Bible"
    );

    let e = lib.remove("ASV").unwrap_err();
    assert_eq!(e.code, ErrorCode::LastBible);
    assert_eq!(files_under(&env.root), before);
}

#[test]
fn removing_an_unknown_module_fails_with_its_code() {
    let env = Env::new();
    let lib = env.start();
    assert_eq!(
        lib.remove("Nope").unwrap_err().code,
        ErrorCode::ModuleNotFound
    );
}

#[test]
fn an_empty_library_lists_nothing() {
    let env = Env::new();
    assert_eq!(
        env.start().list().unwrap(),
        Vec::<step_core::ModuleSummary>::new()
    );
}

#[test]
fn install_status_is_kept_for_a_window_that_opens_late() {
    let env = Env::new();
    let lib = env.start();
    assert!(!lib.install_status().running);
    lib.install_bundled(|_| {}).unwrap();
    let s = lib.install_status();
    assert!(!s.running && s.progress.is_none() && s.error.is_none());

    // A failed installation is remembered with its code.
    let env = Env::new();
    std::fs::write(env.bundled.join("bundled.json"), "not json").unwrap();
    let lib = env.start();
    assert!(lib.install_bundled(|_| {}).is_err());
    assert_eq!(lib.install_status().error.unwrap().code, ErrorCode::Bundled);
}

#[test]
fn status_shows_the_module_being_installed() {
    let env = Env::new();
    let lib = std::sync::Arc::new(env.start());
    let seen = std::sync::Mutex::new(Vec::new());
    let l = lib.clone();
    lib.install_bundled(|p| {
        let s = l.install_status();
        seen.lock()
            .unwrap()
            .push((s.running, s.progress.map(|p| p.module), p.module));
    })
    .unwrap();
    for (running, in_status, from_callback) in seen.into_inner().unwrap() {
        assert!(running);
        assert_eq!(in_status.as_deref(), Some(from_callback.as_str()));
    }
}
