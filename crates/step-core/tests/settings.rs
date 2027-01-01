#![allow(
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

use step_core::{
    ErrorCode, GrammarMark, GrammarStyle, GreekMood, GreekTense, LineShape, Settings,
    SettingsStore, Theme,
};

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

fn open_with(json: &str) -> Settings {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("settings.json"), json).unwrap();
    SettingsStore::open(dir.path()).unwrap().get()
}

fn a_style() -> GrammarStyle {
    let mut style = GrammarStyle {
        swap: true,
        ..GrammarStyle::default()
    };
    style.moods.insert(
        GreekMood::Imperative,
        GrammarMark {
            colour: Some("#aa0011".to_owned()),
            ..GrammarMark::default()
        },
    );
    style.tenses.insert(
        GreekTense::Aorist,
        GrammarMark {
            shape: Some(LineShape::ShortBackArrow),
            off: true,
            ..GrammarMark::default()
        },
    );
    style
}

#[test]
fn an_earlier_settings_file_gets_the_reading_defaults() {
    let s = open_with(r#"{"version":1,"theme":"dark","studyMarks":true}"#);
    assert!(s.study_marks && s.headings);
    assert!(!s.verse_lines && !s.grammar_marks && !s.dyslexia_font);
    assert_eq!(s.grammar_style, GrammarStyle::default());
    assert!(s.grammar_sets.is_empty());
}

#[test]
fn reading_settings_of_a_wrong_type_get_their_default() {
    let s = open_with(
        r#"{"headings":"no","verseLines":1,"grammarMarks":null,"dyslexiaFont":[],
            "grammarStyle":"aspect","grammarSets":[1]}"#,
    );
    assert_eq!(s, Settings::default());
}

#[test]
fn a_wrong_entry_in_the_marks_is_left_out() {
    let s = open_with(
        r##"{"grammarStyle":{
                "tenses":{"aorist":{"shape":"wave","off":true},"never":{"off":true}},
                "moods":{"imperative":{"colour":"url(x)"},"participle":{"colour":"#00ff00"}},
                "stems":7,"nouns":true,"swap":"yes"},
            "grammarSets":{"mine":{"swap":true},"  ":{"swap":true},"broken":3}}"##,
    );
    let style = s.grammar_style;
    assert_eq!(
        style.tenses.get(&GreekTense::Aorist),
        Some(&GrammarMark {
            off: true,
            ..GrammarMark::default()
        })
    );
    assert_eq!(style.tenses.len(), 1);
    // The imperative had nothing but a bad colour.
    assert_eq!(
        style.moods.keys().collect::<Vec<_>>(),
        [&GreekMood::Participle]
    );
    assert!(style.stems.is_empty() && style.nouns && !style.swap);
    assert_eq!(s.grammar_sets.keys().collect::<Vec<_>>(), ["mine"]);
}

#[test]
fn reading_settings_and_marks_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let store = SettingsStore::open(dir.path()).unwrap();
    let wanted = Settings {
        headings: false,
        verse_lines: true,
        grammar_marks: true,
        dyslexia_font: true,
        grammar_style: a_style(),
        grammar_sets: [("commands".to_owned(), a_style())].into(),
        ..store.get()
    };
    store.set(wanted.clone()).unwrap();
    drop(store);
    assert_eq!(SettingsStore::open(dir.path()).unwrap().get(), wanted);
}
