//! The contract with the UI: command names, JSON shapes and error codes, called the way the
//! webview calls them (through Tauri's mock runtime, no window needed).

#![allow(
    clippy::assertions_on_result_states,
    clippy::default_trait_access,
    clippy::let_underscore_must_use,
    clippy::unwrap_in_result,
    reason = "test helpers may panic, and a panic fails the test"
)]

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{json, Value};
use step_core::bundled::{self, BundledModule, Manifest};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{mock_builder, mock_context, noop_assets, MockRuntime, INVOKE_KEY};
use tauri::webview::InvokeRequest;
use tauri::Listener;
use tauri::{App, WebviewWindow, WebviewWindowBuilder};

use super::*;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/jsword-rs/tests/fixtures")
}

/// Copy fixture modules into `dest`; returns nothing, the files are the result.
fn copy_modules(dest: &Path, ids: &[&str]) {
    let storage = jsword_rs::storage::FsStorage::new(fixtures());
    let infos = jsword_rs::module::discover(&storage).unwrap();
    for id in ids {
        let info = infos.iter().find(|i| i.id() == *id).unwrap();
        let files = bundled::module_files(&fixtures(), &info.conf_path, &info.conf).unwrap();
        for rel in files.all() {
            let to = dest.join(rel);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::copy(fixtures().join(rel), to).unwrap();
        }
    }
}

fn make_bundled(dir: &Path, ids: &[&str]) {
    copy_modules(dir, ids);
    let infos = jsword_rs::module::discover(&jsword_rs::storage::FsStorage::new(dir)).unwrap();
    let modules = ids
        .iter()
        .map(|id| {
            let info = infos.iter().find(|i| i.id() == *id).unwrap();
            let files = bundled::module_files(dir, &info.conf_path, &info.conf).unwrap();
            BundledModule {
                id: (*id).into(),
                required: id.starts_with("Strongs"),
                sha256: bundled::digest(dir, &files).unwrap(),
            }
        })
        .collect();
    let manifest = Manifest {
        version: 1,
        modules,
    };
    std::fs::write(
        dir.join("bundled.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
}

/// Stands in for the system dialog: returns the path a test chose, and records progress.
#[derive(Default)]
struct TestHost {
    choice: std::sync::Mutex<Option<PathBuf>>,
    asked: std::sync::Mutex<Vec<SourceKind>>,
    progress: std::sync::Mutex<Vec<ImportProgress>>,
    backup: std::sync::Mutex<Option<PathBuf>>,
}

impl Host for TestHost {
    fn pick(&self, kind: SourceKind) -> Option<PathBuf> {
        self.asked.lock().unwrap().push(kind);
        self.choice.lock().unwrap().clone()
    }
    fn import_progress(&self, progress: &ImportProgress) {
        self.progress.lock().unwrap().push(*progress);
    }
    fn download_progress(&self, _: &DownloadProgress) {}
    fn pick_backup(&self, _save: bool) -> Option<PathBuf> {
        self.backup.lock().unwrap().clone()
    }
}

struct Harness {
    host: Arc<TestHost>,
    tmp: tempfile::TempDir,
    app: App<MockRuntime>,
    window: WebviewWindow<MockRuntime>,
    core: Arc<StepCore>,
    bundled: Option<PathBuf>,
}

fn harness(installed: &[&str], bundled: Option<&[&str]>) -> Harness {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("data");
    copy_modules(&data.join("modules"), installed);
    let bundled_dir = bundled.map(|ids| {
        let d = tmp.path().join("bundled");
        make_bundled(&d, ids);
        d
    });
    let core = Arc::new(
        StepCore::open(Dirs {
            data,
            config: tmp.path().join("config"),
            bundled: bundled_dir.clone(),
        })
        .unwrap(),
    );
    let host = Arc::new(TestHost::default());
    let app = register(mock_builder())
        .manage(AppState {
            core: core.clone(),
            host: host.clone(),
        })
        .build(mock_context(noop_assets()))
        .unwrap();
    let window = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    Harness {
        host,
        tmp,
        app,
        window,
        core,
        bundled: bundled_dir,
    }
}

/// Call a command as the webview does. Ok is the JSON the UI would receive, Err the JSON error.
fn invoke(h: &Harness, cmd: &str, body: Value) -> Result<Value, Value> {
    let request = InvokeRequest {
        cmd: cmd.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        // The address the webview itself has: it differs by platform.
        url: if cfg!(any(windows, target_os = "android")) {
            "http://tauri.localhost"
        } else {
            "tauri://localhost"
        }
        .parse()
        .unwrap(),
        body: InvokeBody::Json(body),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    tauri::test::get_ipc_response(&h.window, request).map(|b| b.deserialize().unwrap())
}

#[test]
fn settings_cross_the_boundary_in_camel_case() {
    let h = harness(&[], None);
    assert_eq!(
        invoke(&h, "get_settings", json!({})).unwrap(),
        json!({"theme": "system", "textSize": 19, "redLetters": true, "verseNumbers": true, "studyMarks": false, "quickLexicon": true, "greekLexicon": "step", "hebrewLexicon": "step", "versionReference": false, "differencesHideStudy": true, "wordForms": [], "interlinearLines": ["original", "transliteration"], "headings": true, "verseLines": false, "grammarMarks": false, "dyslexiaFont": false, "grammarStyle": {"tenses": {}, "moods": {}, "forms": {}, "stems": {}, "swap": false, "passiveTint": {"on": false}, "middleTint": {"on": false}, "nouns": false, "genders": {}}, "grammarSets": {}})
    );
    let saved = invoke(
        &h,
        "set_settings",
        json!({"settings": {"theme": "dark", "textSize": 22, "redLetters": false, "verseNumbers": true, "studyMarks": true, "quickLexicon": true, "greekLexicon": "step", "hebrewLexicon": "step", "versionReference": false, "differencesHideStudy": true, "wordForms": [], "interlinearLines": ["original", "transliteration"], "headings": true, "verseLines": false, "grammarMarks": false, "dyslexiaFont": false, "grammarStyle": {"tenses": {}, "moods": {}, "forms": {}, "stems": {}, "swap": false, "passiveTint": {"on": false}, "middleTint": {"on": false}, "nouns": false, "genders": {}}, "grammarSets": {}}}),
    )
    .unwrap();
    assert_eq!(saved["textSize"], 22);
    assert_eq!(h.core.settings.get().text_size, 22);
}

#[test]
fn a_refused_setting_comes_back_as_code_and_message() {
    let h = harness(&[], None);
    let err = invoke(
        &h,
        "set_settings",
        json!({"settings": {"theme": "dark", "textSize": 60, "redLetters": true, "verseNumbers": true, "studyMarks": false, "quickLexicon": true, "greekLexicon": "step", "hebrewLexicon": "step", "versionReference": false, "differencesHideStudy": true, "wordForms": [], "interlinearLines": ["original", "transliteration"], "headings": true, "verseLines": false, "grammarMarks": false, "dyslexiaFont": false, "grammarStyle": {"tenses": {}, "moods": {}, "forms": {}, "stems": {}, "swap": false, "passiveTint": {"on": false}, "middleTint": {"on": false}, "nouns": false, "genders": {}}, "grammarSets": {}}}),
    )
    .unwrap_err();
    assert_eq!(err["code"], "invalid_text_size");
    let message = err["message"].as_str().unwrap();
    assert!(
        message.contains("14") && message.contains("28"),
        "{message}"
    );
    assert_eq!(h.core.settings.get().text_size, 19);
}

#[test]
fn modules_are_listed_with_what_the_library_screen_needs() {
    let h = harness(&["ASV", "StrongsGreek"], None);
    let list = invoke(&h, "list_modules", json!({})).unwrap();
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 2);
    let asv = &list[0];
    assert_eq!(asv["id"], "ASV");
    assert_eq!(asv["kind"], "bible");
    assert_eq!(asv["licence"], "Public Domain");
    assert_eq!(asv["canRemove"], false); // the only Bible
    assert_eq!(asv["removeBlock"]["code"], "last_bible");
    assert!(asv["sizeBytes"].as_u64().unwrap() > 0);
    assert_eq!(list[1]["kind"], "lexicon");
    assert_eq!(list[1]["required"], true);
}

#[test]
fn the_rules_hold_when_the_ui_is_skipped() {
    let h = harness(&["ASV", "StrongsGreek"], None);
    let err = invoke(&h, "remove_module", json!({"id": "StrongsGreek"})).unwrap_err();
    assert_eq!(err["code"], "required_module");
    let err = invoke(&h, "remove_module", json!({"id": "ASV"})).unwrap_err();
    assert_eq!(err["code"], "last_bible");
    let err = invoke(&h, "remove_module", json!({"id": "Nope"})).unwrap_err();
    assert_eq!(err["code"], "module_not_found");
    assert_eq!(
        invoke(&h, "list_modules", json!({}))
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn a_bible_can_be_removed_while_another_remains() {
    let h = harness(&["ASV", "FxEnglish"], None);
    assert_eq!(
        invoke(&h, "remove_module", json!({"id": "ASV"})).unwrap(),
        Value::Null
    );
    let ids: Vec<_> = invoke(&h, "list_modules", json!({}))
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(ids, ["FxEnglish"]);
}

#[test]
fn app_info_names_the_library_folder() {
    let h = harness(&[], None);
    let info = invoke(&h, "app_info", json!({})).unwrap();
    assert_eq!(info["name"], "ma.a.lah");
    assert_eq!(info["version"], env!("CARGO_PKG_VERSION"));
    assert!(info["libraryPath"].as_str().unwrap().ends_with("modules"));
}

#[test]
fn the_first_start_installation_reports_progress_and_the_end() {
    let h = harness(&[], Some(&["ASV", "StrongsGreek"]));
    let (progress_tx, progress_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    h.app.listen("install-progress", move |e| {
        let _ = progress_tx.send(serde_json::from_str::<Value>(e.payload()).unwrap());
    });
    h.app.listen("install-done", move |e| {
        let _ = done_tx.send(serde_json::from_str::<Value>(e.payload()).unwrap());
    });

    install_in_background(h.core.clone(), h.app.handle().clone());

    let done = done_rx
        .recv_timeout(Duration::from_secs(20))
        .expect("install-done");
    assert_eq!(done, Value::Null);
    let first = progress_rx
        .recv_timeout(Duration::from_secs(1))
        .expect("install-progress");
    assert_eq!(first["total"], 2);
    assert_eq!(first["index"], 1);

    let ids: Vec<_> = invoke(&h, "list_modules", json!({}))
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(ids, ["ASV", "StrongsGreek"]);
    let status = invoke(&h, "install_status", json!({})).unwrap();
    assert_eq!(
        status,
        json!({"running": false, "progress": null, "error": null})
    );
}

#[test]
fn a_damaged_bundle_is_reported_with_its_code() {
    let h = harness(&[], Some(&["ASV"]));
    std::fs::write(h.bundled.as_ref().unwrap().join("bundled.json"), "nope").unwrap();
    let (done_tx, done_rx) = mpsc::channel();
    h.app.listen("install-done", move |e| {
        let _ = done_tx.send(serde_json::from_str::<Value>(e.payload()).unwrap());
    });
    install_in_background(h.core.clone(), h.app.handle().clone());
    let done = done_rx.recv_timeout(Duration::from_secs(20)).unwrap();
    assert_eq!(done["code"], "bundled");
    let status = invoke(&h, "install_status", json!({})).unwrap();
    assert_eq!(status["error"]["code"], "bundled");
}

#[test]
fn bundled_modules_are_used_only_when_the_build_has_them() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(bundled_dir(None), None);
    assert_eq!(bundled_dir(Some(tmp.path().to_owned())), None);
    std::fs::create_dir_all(tmp.path().join("bundled")).unwrap();
    assert_eq!(
        bundled_dir(Some(tmp.path().to_owned())),
        None,
        "a folder without bundled.json"
    );
    std::fs::write(tmp.path().join("bundled/bundled.json"), "{}").unwrap();
    assert_eq!(
        bundled_dir(Some(tmp.path().to_owned())),
        Some(tmp.path().join("bundled"))
    );
}

#[test]
fn import_reports_what_was_added_and_skipped() {
    let h = harness(&["ASV"], None);
    let src = h.tmp.path().join("pack");
    copy_modules(&src, &["ASV", "OSHB"]);
    *h.host.choice.lock().unwrap() = Some(src);

    let report = invoke(&h, "import_modules", json!({"kind": "folder"})).unwrap();
    assert_eq!(
        report,
        json!({"imported": ["OSHB"], "skipped": [{"id": "ASV", "reason": "already_installed"}]})
    );
    assert_eq!(*h.host.asked.lock().unwrap(), [SourceKind::Folder]);
    let progress = h.host.progress.lock().unwrap();
    assert_eq!(progress.last().unwrap().done, 1);
    let list = invoke(&h, "list_modules", json!({})).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 2);
    assert_eq!(list[1]["needsKey"], false);
}

#[test]
fn cancelling_the_dialog_imports_nothing() {
    let h = harness(&["ASV"], None);
    let out = invoke(&h, "import_modules", json!({"kind": "zip"})).unwrap();
    assert_eq!(out, Value::Null);
    assert_eq!(*h.host.asked.lock().unwrap(), [SourceKind::Zip]);
    assert!(h.host.progress.lock().unwrap().is_empty());
}

#[test]
fn a_failed_import_comes_back_as_code_and_message() {
    let h = harness(&["ASV"], None);
    let empty = h.tmp.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    *h.host.choice.lock().unwrap() = Some(empty);
    let err = invoke(&h, "import_modules", json!({"kind": "folder"})).unwrap_err();
    assert_eq!(err["code"], "no_modules");
    assert!(err["message"].as_str().unwrap().contains("no modules"));
    let list = invoke(&h, "list_modules", json!({})).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 1);
}

#[test]
fn the_window_cannot_choose_the_path() {
    let h = harness(&[], None);
    // A path in the request is not part of the command: the dialog decides, and with no choice
    // made nothing is imported.
    let out = invoke(
        &h,
        "import_modules",
        json!({"kind": "folder", "path": "/etc"}),
    )
    .unwrap();
    assert_eq!(out, Value::Null);
    // Only the two kinds are accepted.
    assert!(invoke(&h, "import_modules", json!({"kind": "anything"})).is_err());
}

// ------------------------------------------------------------------------------------ reading

#[test]
fn books_come_with_names_chapter_counts_and_verses() {
    let h = harness(&["ASV"], None);
    let books = invoke(&h, "list_books", json!({"module": "ASV"})).unwrap();
    let books = books.as_array().unwrap();
    let john = books.iter().find(|b| b["osis"] == "John").unwrap();
    assert_eq!(john["name"], "John");
    assert_eq!(john["chapters"], 21);
    assert_eq!(john["testament"], "nt");
    assert_eq!(john["hasText"], true);
    assert_eq!(john["verses"][2], 36); // John 3 has 36 verses
    let err = invoke(&h, "list_books", json!({"module": "Nope"})).unwrap_err();
    assert_eq!(err["code"], "module_not_found");
}

#[test]
fn a_chapter_crosses_the_boundary_as_a_view_tree_in_camel_case() {
    let h = harness(&["ASV"], None);
    let chapter = invoke(
        &h,
        "get_chapter",
        json!({"module": "ASV", "book": "Ps", "chapter": 23}),
    )
    .unwrap();
    assert_eq!(chapter["title"], "Psalms 23");
    assert_eq!(chapter["bookName"], "Psalms");
    assert_eq!(chapter["direction"], "ltr");
    assert_eq!(chapter["empty"], false);
    assert_eq!(chapter["previous"]["chapter"], 22);
    assert_eq!(chapter["next"]["chapter"], 24);
    assert!(chapter["blocks"][0]["type"].is_string());
    let err = invoke(
        &h,
        "get_chapter",
        json!({"module": "ASV", "book": "John", "chapter": 99}),
    )
    .unwrap_err();
    assert_eq!(err["code"], "invalid_reference");
}

#[test]
fn versions_side_by_side_come_as_rows_of_cells() {
    let h = harness(&["ASV", "OSHB"], None);
    let p = invoke(
        &h,
        "get_parallel",
        json!({"modules": ["ASV", "OSHB"], "book": "Ps", "chapter": 23}),
    )
    .unwrap();
    assert_eq!(p["title"], "Psalms 23");
    assert_eq!(p["panes"][1]["module"], "OSHB");
    assert_eq!(p["panes"][1]["direction"], "rtl");
    // The Hebrew verse 1 holds the English title and verse 1, so it spans two rows.
    assert_eq!(p["rows"][0]["cells"][1]["span"], 2);
    assert_eq!(p["rows"][1]["cells"][1]["kind"], "covered");
    assert_eq!(p["rows"][1]["cells"][0]["reference"], "Psalms 23:1");
    // Differences are asked for with one more argument; another language is left alone.
    let marked = invoke(
        &h,
        "get_parallel",
        json!({"modules": ["ASV", "OSHB"], "book": "Ps", "chapter": 23, "differences": true}),
    )
    .unwrap();
    assert_eq!(marked["rows"], p["rows"]);
    let err = invoke(
        &h,
        "get_parallel",
        json!({"modules": ["OSHB", "ASV"], "book": "John", "chapter": 3}),
    )
    .unwrap_err();
    assert_eq!(err["code"], "no_such_book");
}

#[test]
fn a_chapter_word_by_word_comes_as_columns() {
    let h = harness(&["ASV", "OSHB"], None);
    let p = invoke(
        &h,
        "get_interlinear",
        json!({
            "modules": ["OSHB", "ASV"], "book": "Ps", "chapter": 23,
            "lexicons": {"greek": "step", "hebrew": "step"},
        }),
    )
    .unwrap();
    assert_eq!(p["panes"][1]["pane"]["module"], "ASV");
    assert_eq!(p["panes"][1]["wordData"], true);
    assert!(p["verses"][0]["columns"][0]["under"].is_array());
}

#[test]
fn a_typed_reference_becomes_a_place_or_a_message() {
    let h = harness(&["ASV"], None);
    let place = invoke(
        &h,
        "resolve_reference",
        json!({"module": "ASV", "text": "Jn 3:16-18"}),
    )
    .unwrap();
    assert_eq!(
        place,
        json!({"book": "John", "chapter": 3, "verse": 16, "verseEnd": 18})
    );
    let err = invoke(
        &h,
        "resolve_reference",
        json!({"module": "ASV", "text": "John 99"}),
    )
    .unwrap_err();
    assert_eq!(err["code"], "invalid_reference");
    assert!(err["message"]
        .as_str()
        .unwrap()
        .contains("John has 21 chapters"));
}

#[test]
fn a_place_follows_the_verse_mapping_to_another_version() {
    let h = harness(&["ASV", "OSHB"], None);
    let place = invoke(
        &h,
        "convert_place",
        json!({"from": "ASV", "to": "OSHB", "place": {"book": "Ps", "chapter": 3, "verse": 1}}),
    )
    .unwrap();
    assert_eq!(place["verse"], 2);
    let err = invoke(
        &h,
        "convert_place",
        json!({"from": "ASV", "to": "OSHB", "place": {"book": "John", "chapter": 1}}),
    )
    .unwrap_err();
    assert_eq!(err["code"], "no_such_book");
}

#[test]
fn the_step_lexicon_and_the_lexicon_list_answer_through_commands() {
    let h = harness(&["StrongsGreek"], None);
    let entry = invoke(
        &h,
        "get_lexicon_entry",
        json!({"strongs": "G2424", "source": "step"}),
    )
    .unwrap();
    assert_eq!(entry["module"], "step");
    assert_eq!(entry["senses"][2]["gloss"], "Joshua");
    let list = invoke(&h, "list_lexicons", json!({"language": "greek"})).unwrap();
    assert_eq!(list[0]["id"], "step");
    assert_eq!(list[1]["id"], "StrongsGreek");
}

#[test]
fn a_lexicon_entry_crosses_the_boundary_in_camel_case() {
    let h = harness(&["StrongsGreek", "StrongsHebrew"], None);
    let entry = invoke(&h, "get_lexicon_entry", json!({"strongs": "G26"})).unwrap();
    assert_eq!(entry["number"], "G26");
    assert_eq!(entry["module"], "StrongsGreek");
    assert!(entry["moduleName"].is_string());
    assert_eq!(entry["headword"], "ἀγάπη");
    assert_eq!(entry["etymology"][1]["kind"], "link");
    assert_eq!(entry["etymology"][1]["number"], "G25");
    assert!(entry["renderings"].is_string());
    // a headword from elsewhere is credited; the key is left out when there is none
    assert!(entry.get("headwordSource").is_none());
    let h776 = invoke(&h, "get_lexicon_entry", json!({"strongs": "H776"})).unwrap();
    assert_eq!(h776["headword"], "אֶרֶץ");
    assert!(h776["headwordSource"].is_string());
    assert_eq!(h776["transliteration"], "'erets");
    // errors keep their codes
    let missing = invoke(&h, "get_lexicon_entry", json!({"strongs": "G9999"})).unwrap_err();
    assert_eq!(missing["code"], "no_such_entry");
    let bad = invoke(&h, "get_lexicon_entry", json!({"strongs": "nonsense"})).unwrap_err();
    assert_eq!(bad["code"], "no_such_entry");
    let only_greek = harness(&["StrongsGreek"], None);
    let none = invoke(&only_greek, "get_lexicon_entry", json!({"strongs": "H776"})).unwrap_err();
    assert_eq!(none["code"], "no_lexicon");
}

#[test]
fn morphology_codes_come_back_expanded_or_as_unknown_values() {
    let h = harness(&["ASV"], None);
    let out = invoke(
        &h,
        "expand_morphology",
        json!({"codes": ["robinson:V-IAI-3S", "robinson:V-XYZ-3S"]}),
    )
    .unwrap();
    assert_eq!(out[0]["kind"], "expanded");
    assert_eq!(out[0]["source"], "table");
    assert_eq!(out[0]["parts"][0]["rows"][0]["label"], "Function");
    assert_eq!(out[0]["parts"][0]["rows"][0]["value"], "Verb");
    assert_eq!(out[1]["kind"], "unknown");
    assert_eq!(out[1]["code"], "robinson:V-XYZ-3S");
    assert!(out[1]["reason"].is_string());
    assert_eq!(
        invoke(&h, "expand_morphology", json!({"codes": []})).unwrap(),
        json!([])
    );
}

#[test]
fn the_reading_state_is_kept_and_made_usable() {
    let h = harness(&["ASV", "FxEnglish"], None);
    let first = invoke(&h, "get_reading_state", json!({})).unwrap();
    assert_eq!(first["parallel"], false);
    assert_eq!(first["place"]["book"], "John");
    let saved = invoke(
        &h,
        "set_reading_state",
        json!({"reading": {
            "modules": ["FxEnglish", "Gone"],
            "parallel": true,
            "place": {"book": "Ps", "chapter": 23}
        }}),
    )
    .unwrap();
    // The removed version is dropped, and one version cannot be parallel.
    assert_eq!(saved["modules"], json!(["FxEnglish"]));
    assert_eq!(saved["parallel"], false);
    assert_eq!(saved["place"]["chapter"], 23);
    let again = invoke(&h, "get_reading_state", json!({})).unwrap();
    assert_eq!(again, saved);
}

#[test]
fn a_search_crosses_the_boundary_and_tells_how_the_index_goes() {
    let h = harness(&["ASV"], None);
    let (send, receive) = mpsc::channel();
    h.app.listen_any("index-done", move |e| {
        let _ = send.send(e.payload().to_owned());
    });
    follow_indexes(&h.core, h.app.handle().clone());

    assert_eq!(
        invoke(&h, "index_status", json!({"module": "ASV"})).unwrap(),
        json!({"state": "no_index"})
    );
    invoke(&h, "ensure_index", json!({"module": "ASV"})).unwrap();
    let done = receive.recv_timeout(Duration::from_secs(120)).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&done).unwrap(),
        json!({"kind": "done", "module": "ASV"})
    );

    let query = json!({"modules": ["ASV"], "mode": "phrase", "text": "God so loved", "scope": {"kind": "range", "text": "John"}});
    let found = invoke(
        &h,
        "search",
        json!({"query": query, "offset": 0, "limit": 10}),
    )
    .unwrap();
    assert_eq!(found["state"], "ready");
    assert_eq!(found["total"], 1);
    assert_eq!(found["hasStrongsData"], true);
    assert_eq!(found["hits"][0]["key"]["verse"], 16);
    assert_eq!(
        invoke(
            &h,
            "read_search_range",
            json!({"module": "ASV", "text": "mt 5-7"})
        )
        .unwrap(),
        json!("Matthew 5-7")
    );
    let err = invoke(
        &h,
        "read_search_range",
        json!({"module": "ASV", "text": "nowhere"}),
    )
    .unwrap_err();
    assert_eq!(err["code"], "invalid_scope");
    let subjects = invoke(
        &h,
        "search_subjects",
        json!({"modules": ["ASV"], "text": "adam creation", "scope": {"kind": "all"}}),
    )
    .unwrap();
    let id = subjects["topics"][0]["entries"][0]["id"].clone();
    let verses = invoke(
        &h,
        "get_subject_verses",
        json!({"modules": ["ASV"], "id": id, "scope": {"kind": "all"}, "offset": 0, "limit": 5}),
    )
    .unwrap();
    assert_eq!(verses["state"], "ready");
    let count = invoke(
        &h,
        "count_strongs",
        json!({"module": "ASV", "number": "G25"}),
    )
    .unwrap();
    assert_eq!(
        (&count["state"], &count["scope"]),
        (&json!("ready"), &json!("nt"))
    );
    assert!(count["count"].as_u64().unwrap() > 0);
    let words = invoke(
        &h,
        "get_verse_words",
        json!({"module": "ASV", "place": {"book": "John", "chapter": 3, "verse": 16}}),
    )
    .unwrap();
    assert!(words["words"]
        .as_array()
        .unwrap()
        .iter()
        .any(|w| w["number"] == "G25" && w["inBook"].as_u64().is_some_and(|n| n > 0)));
    for by in ["meaning", "vocabulary"] {
        let related = invoke(
            &h,
            "get_related_verses",
            json!({"module": "ASV", "place": {"book": "John", "chapter": 3, "verse": 16}, "by": by}),
        )
        .unwrap();
        assert!(related["total"].as_u64().unwrap() > 0, "{by}");
    }
}

#[test]
fn repository_commands_keep_the_notice_and_name_their_arguments() {
    let h = harness(&["ASV"], None);
    let list = invoke(&h, "list_repositories", json!({})).unwrap();
    assert_eq!(list["noticeAccepted"], json!(false));
    assert_eq!(list["repositories"][0]["id"], json!("crosswire"));

    let added = invoke(
        &h,
        "add_repository",
        json!({"name": "Mine", "catalogUrl": "https://example.org/raw", "packageUrl": "https://example.org/zip"}),
    )
    .unwrap();
    let id = added["id"].clone();
    invoke(
        &h,
        "set_repository_enabled",
        json!({"id": id, "enabled": false}),
    )
    .unwrap();
    invoke(&h, "remove_repository", json!({"id": id})).unwrap();

    // Nothing is sent: there is no saved list, and a request needs the notice first.
    let none = invoke(&h, "get_saved_catalog", json!({"repository": "crosswire"})).unwrap();
    assert_eq!(none, Value::Null);
    let e = invoke(
        &h,
        "get_catalog",
        json!({"repository": "crosswire", "refresh": true}),
    );
    assert_eq!(e.unwrap_err()["code"], json!("notice_required"));
    let e = invoke(
        &h,
        "download_module",
        json!({"repository": "crosswire", "id": "KJV"}),
    );
    assert_eq!(e.unwrap_err()["code"], json!("notice_required"));
    invoke(&h, "cancel_download", json!({})).unwrap();
    invoke(&h, "accept_network_notice", json!({})).unwrap();
}

#[test]
fn notes_cross_the_boundary_and_the_backup_file_is_chosen_by_the_host() {
    let h = harness(&["ASV"], None);
    let saved = invoke(
        &h,
        "save_item",
        json!({"item": {"kind": "highlight", "module": "ASV", "book": "John", "chapter": 3,
            "verse": 16, "endVerse": 16, "colour": "green"}}),
    )
    .unwrap();
    assert_eq!(saved["v11n"], "KJV");
    let id = saved["id"].as_str().unwrap();

    let marks = invoke(
        &h,
        "chapter_marks",
        json!({"module": "ASV", "book": "John", "chapter": 3}),
    )
    .unwrap();
    assert_eq!(
        marks,
        json!([{"verse": 16, "highlight": {"id": id, "colour": "green"}, "notes": []}])
    );
    assert_eq!(invoke(&h, "get_item", json!({"id": id})).unwrap(), saved);
    let listed = invoke(&h, "list_items", json!({"filter": {"query": "John 3"}})).unwrap();
    assert_eq!(listed, json!([saved]));

    // Cancelled dialogs do nothing.
    assert_eq!(invoke(&h, "export_items", json!({})).unwrap(), json!(null));
    assert_eq!(invoke(&h, "import_items", json!({})).unwrap(), json!(null));
    *h.host.backup.lock().unwrap() = Some(h.tmp.path().join("notes.json"));
    assert_eq!(invoke(&h, "export_items", json!({})).unwrap(), json!(1));
    assert_eq!(invoke(&h, "delete_item", json!({"id": id})).unwrap(), saved);
    assert_eq!(
        invoke(&h, "import_items", json!({})).unwrap(),
        json!({"added": 1, "updated": 0, "unchanged": 0})
    );

    let place = json!({"book": "John", "chapter": 3});
    invoke(&h, "record_place", json!({"module": "ASV", "place": place})).unwrap();
    assert_eq!(
        invoke(&h, "recent_places", json!({"module": "ASV"})).unwrap(),
        json!([place])
    );
    assert_eq!(
        invoke(&h, "user_data_notice", json!({})).unwrap(),
        json!(null)
    );
}
