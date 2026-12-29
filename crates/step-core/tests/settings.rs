use step_core::{ErrorCode, Settings, SettingsStore, Theme};

#[test]
fn first_start_uses_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let s = SettingsStore::open(dir.path()).unwrap().get();
    assert_eq!(s.theme, Theme::System);
    assert_eq!(s.text_size, 19);
    assert!(s.red_letters && s.verse_numbers);
}

#[test]
fn change_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let store = SettingsStore::open(dir.path()).unwrap();
    store
        .set(Settings {
            text_size: 22,
            theme: Theme::Dark,
            study_marks: true,
            version_reference: true,
            word_forms: Vec::new(),
            ..store.get()
        })
        .unwrap();
    drop(store);
    let s = SettingsStore::open(dir.path()).unwrap().get();
    assert_eq!(
        (s.text_size, s.theme, s.study_marks),
        (22, Theme::Dark, true)
    );
}

#[test]
fn size_out_of_range_is_refused_and_nothing_changes() {
    let dir = tempfile::tempdir().unwrap();
    let store = SettingsStore::open(dir.path()).unwrap();
    store
        .set(Settings {
            text_size: 22,
            ..store.get()
        })
        .unwrap();
    for bad in [60u8, 13, 29, 0] {
        let e = store
            .set(Settings {
                text_size: bad,
                ..store.get()
            })
            .unwrap_err();
        assert_eq!(e.code, ErrorCode::InvalidTextSize);
        assert!(
            e.message.contains("14") && e.message.contains("28"),
            "{}",
            e.message
        );
    }
    assert_eq!(store.get().text_size, 22);
    assert_eq!(SettingsStore::open(dir.path()).unwrap().get().text_size, 22);
}

#[test]
fn damaged_file_is_kept_as_bad_and_defaults_are_used() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("settings.json"), "this is not json {").unwrap();
    let store = SettingsStore::open(dir.path()).unwrap();
    assert_eq!(store.get(), Settings::default());
    assert_eq!(
        std::fs::read_to_string(dir.path().join("settings.json.bad")).unwrap(),
        "this is not json {"
    );
    assert!(!dir.path().join("settings.json").exists());
}

#[test]
fn a_json_value_that_is_not_an_object_counts_as_damaged() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("settings.json"), "[1,2]").unwrap();
    assert_eq!(
        SettingsStore::open(dir.path()).unwrap().get(),
        Settings::default()
    );
    assert!(dir.path().join("settings.json.bad").exists());
}

#[test]
fn missing_or_wrong_keys_get_their_default() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        r#"{"version":1,"theme":"dark","textSize":"big","redLetters":false}"#,
    )
    .unwrap();
    let s = SettingsStore::open(dir.path()).unwrap().get();
    assert_eq!(s.theme, Theme::Dark);
    assert_eq!(s.text_size, 19);
    assert!(!s.red_letters);
    assert!(s.verse_numbers);
    // A readable file is never moved aside.
    assert!(!dir.path().join("settings.json.bad").exists());
}

#[test]
fn an_out_of_range_size_in_the_file_gets_the_default() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("settings.json"), r#"{"textSize":99}"#).unwrap();
    assert_eq!(SettingsStore::open(dir.path()).unwrap().get().text_size, 19);
}

#[test]
fn saving_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let store = SettingsStore::open(dir.path()).unwrap();
    store
        .set(Settings {
            red_letters: false,
            ..store.get()
        })
        .unwrap();
    let names: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("settings.json")]);
}
