//! Notes, bookmarks, highlights and recent places.

#![allow(
    clippy::assertions_on_result_states,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use common::copy_modules;
use step_core::{
    Dirs, ErrorCode, HighlightColour, Item, ItemFilter, ItemKind, ItemRef, Place, StepCore,
};

struct Env {
    tmp: tempfile::TempDir,
    core: StepCore,
}

fn open(tmp: &std::path::Path) -> StepCore {
    StepCore::open(Dirs {
        data: tmp.join("data"),
        config: tmp.join("config"),
        bundled: None,
    })
    .unwrap()
}

/// ASV has the KJV numbering, OSHB the Hebrew one.
fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    copy_modules(&tmp.path().join("data/modules"), &["ASV", "OSHB"]);
    let core = open(tmp.path());
    Env { tmp, core }
}

fn item(kind: ItemKind, book: &str, chapter: u32, verse: u32) -> Item {
    Item {
        id: String::new(),
        kind,
        module: "ASV".into(),
        v11n: String::new(),
        book: book.into(),
        chapter,
        verse,
        end_verse: verse,
        text: String::new(),
        colour: (kind == ItemKind::Highlight).then_some(HighlightColour::Yellow),
        refs: Vec::new(),
        created: 0,
        updated: 0,
    }
}

fn note(book: &str, chapter: u32, verse: u32, text: &str) -> Item {
    Item {
        text: text.into(),
        ..item(ItemKind::Note, book, chapter, verse)
    }
}

impl Env {
    fn save(&self, item: Item) -> Item {
        self.core.userdata.save(&self.core.library, item).unwrap()
    }

    fn marked(&self, module: &str, book: &str, chapter: u32) -> Vec<u32> {
        self.core
            .userdata
            .chapter_marks(&self.core.library, module, book, chapter)
            .unwrap()
            .into_iter()
            .map(|m| m.verse)
            .collect()
    }

    fn all(&self) -> Vec<Item> {
        self.core.userdata.list(&ItemFilter::default()).unwrap()
    }

    fn find(&self, query: &str) -> Vec<String> {
        self.core
            .userdata
            .list(&ItemFilter {
                kind: None,
                query: query.into(),
            })
            .unwrap()
            .into_iter()
            .map(|i| i.id)
            .collect()
    }
}

#[test]
fn items_survive_a_restart_and_the_removal_of_their_bible() {
    let e = env();
    let mut n = note("John", 3, 16, "God so loved");
    n.end_verse = 17;
    n.refs = vec![ItemRef {
        v11n: "KJV".into(),
        osis: "Rom.5.8".into(),
    }];
    let saved = e.save(n);
    assert_eq!(saved.v11n, "KJV");
    assert_eq!(saved.id.len(), 32);
    assert!(saved.created > 0);
    e.core.library.remove("ASV").unwrap();
    let again = open(e.tmp.path());
    assert_eq!(again.userdata.get(&saved.id).unwrap(), saved);
}

#[test]
fn a_mark_is_on_its_verse_in_every_numbering() {
    let e = env();
    e.save(note("Ps", 51, 1, "a title in Hebrew"));
    assert_eq!(e.marked("ASV", "Ps", 51), [1]);
    assert_eq!(e.marked("OSHB", "Ps", 51), [3]);
    assert_eq!(e.marked("OSHB", "Ps", 50), [] as [u32; 0]);
    // Made on the Hebrew side, seen on the English one.
    let mut hebrew = note("Joel", 3, 1, "spirit");
    hebrew.module = "OSHB".into();
    e.save(hebrew);
    assert_eq!(e.marked("ASV", "Joel", 2), [28]);
}

#[test]
fn a_verse_has_one_bookmark_and_one_highlight_and_any_number_of_notes() {
    let e = env();
    e.save(item(ItemKind::Highlight, "Ps", 51, 1));
    e.save(item(ItemKind::Bookmark, "Ps", 51, 1));
    e.save(note("Ps", 51, 1, "one"));
    e.save(note("Ps", 51, 1, "two"));
    // The same verse, named in the other numbering.
    let mut blue = item(ItemKind::Highlight, "Ps", 51, 3);
    blue.module = "OSHB".into();
    blue.colour = Some(HighlightColour::Blue);
    e.save(blue);
    let marks = e
        .core
        .userdata
        .chapter_marks(&e.core.library, "ASV", "Ps", 51)
        .unwrap();
    assert_eq!(marks.len(), 1);
    assert_eq!(
        marks[0].highlight.as_ref().map(|h| h.colour),
        Some(HighlightColour::Blue)
    );
    assert!(marks[0].bookmark.is_some());
    assert_eq!(marks[0].notes.len(), 2);
    assert_eq!(e.all().len(), 4);
}

#[test]
fn saving_again_changes_the_text_and_undo_restores_a_deleted_item() {
    let e = env();
    let saved = e.save(note("Gen", 1, 1, "first"));
    let edited = e.save(Item {
        text: "second".into(),
        // An edit does not move an item.
        verse: 5,
        end_verse: 5,
        ..saved.clone()
    });
    assert_eq!((edited.verse, edited.text.as_str()), (1, "second"));
    assert_eq!(edited.created, saved.created);
    let deleted = e.core.userdata.delete(&saved.id).unwrap();
    assert_eq!(e.all(), [] as [step_core::Item; 0]);
    assert_eq!(
        e.core.userdata.get(&saved.id).unwrap_err().code,
        ErrorCode::ItemNotFound
    );
    assert_eq!(e.save(deleted.clone()), deleted);
}

#[test]
fn a_reference_without_a_numbering_takes_the_items_own() {
    let env = env();
    let mut n = note("John", 3, 3, "x");
    let mut saved = env.save(n.clone());
    saved.refs = vec![ItemRef {
        v11n: String::new(),
        osis: "John.3.16".into(),
    }];
    let edited = env.save(saved.clone());
    assert_eq!(edited.refs[0].v11n, edited.v11n);
    n.refs = saved.refs;
    let new = env.save(n);
    assert_eq!(new.refs[0].v11n, new.v11n);
}

#[test]
fn a_verse_that_does_not_exist_is_refused() {
    let e = env();
    for bad in [
        note("Gen", 1, 99, "x"),
        note("Gen", 0, 1, "x"),
        note("Nope", 1, 1, "x"),
        Item {
            colour: None,
            ..item(ItemKind::Highlight, "Gen", 1, 1)
        },
        Item {
            end_verse: 2,
            ..item(ItemKind::Bookmark, "Gen", 1, 1)
        },
    ] {
        let err = e.core.userdata.save(&e.core.library, bad).unwrap_err();
        assert_eq!(err.code, ErrorCode::InvalidItem);
    }
    assert_eq!(e.all(), [] as [step_core::Item; 0]);
}

#[test]
fn a_search_ignores_case_and_accents_and_takes_a_reference() {
    let e = env();
    let greek = e.save(note("John", 1, 1, "Ἐν ἀρχῇ ἦν ὁ Λόγος, the Word"));
    let psalm = e.save(note("Ps", 51, 1, "mercy"));
    assert_eq!(e.find("λογοσ"), std::slice::from_ref(&greek.id));
    assert_eq!(e.find("THE WOR"), [greek.id]);
    assert_eq!(e.find("Ps 51"), [psalm.id]);
    assert_eq!(e.find("nothing"), [] as [std::string::String; 0]);
    let kinds = e
        .core
        .userdata
        .list(&ItemFilter {
            kind: Some(ItemKind::Bookmark),
            query: String::new(),
        })
        .unwrap();
    assert_eq!(kinds, [] as [step_core::Item; 0]);
}

#[test]
fn a_backup_merges_by_id_and_a_bad_file_changes_nothing() {
    let e = env();
    let file = e.tmp.path().join("backup.json");
    let kept = e.save(note("Gen", 1, 1, "one"));
    let gone = e.save(item(ItemKind::Bookmark, "Gen", 1, 2));
    assert_eq!(e.core.userdata.export(&file).unwrap(), 2);

    let twice = e.core.userdata.import(&file).unwrap();
    assert_eq!((twice.added, twice.updated, twice.unchanged), (0, 0, 2));

    // The newer version wins, in either direction.
    std::thread::sleep(std::time::Duration::from_millis(5));
    let newer = e.save(Item {
        text: "edited".into(),
        ..kept.clone()
    });
    e.core.userdata.delete(&gone.id).unwrap();
    let counts = e.core.userdata.import(&file).unwrap();
    assert_eq!((counts.added, counts.updated, counts.unchanged), (1, 0, 1));
    assert_eq!(e.core.userdata.get(&kept.id).unwrap(), newer);

    // A newer bookmark on the verse is not replaced by the older one in the file.
    e.core.userdata.delete(&gone.id).unwrap();
    let again = e.save(item(ItemKind::Bookmark, "Gen", 1, 2));
    let counts = e.core.userdata.import(&file).unwrap();
    assert_eq!((counts.added, counts.unchanged), (0, 2));
    assert!(e.core.userdata.get(&again.id).is_ok());

    let before = e.all();
    let text = std::fs::read_to_string(&file).unwrap();
    for bad in [
        "not json".to_owned(),
        "{}".to_owned(),
        text.replace("\"version\": 1", "\"version\": 2"),
        // One good item and one on a verse that does not exist: neither is imported.
        text.replacen("\"verse\": 2", "\"verse\": 999", 1),
    ] {
        std::fs::write(&file, &bad).unwrap();
        let err = e.core.userdata.import(&file).unwrap_err();
        assert_eq!(err.code, ErrorCode::BadBackup, "{bad}");
        assert!(!err.message.contains("one"), "{}", err.message);
    }
    assert_eq!(e.all(), before);
}

#[test]
fn a_damaged_database_is_put_aside_and_said() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    let damaged = "this is not a database ".repeat(200);
    std::fs::write(data.join("user.db"), &damaged).unwrap();
    let core = open(tmp.path());
    assert!(core.userdata.notice().unwrap().contains("user.db.damaged-"));
    assert_eq!(
        core.userdata.list(&ItemFilter::default()).unwrap(),
        [] as [step_core::Item; 0]
    );
    let kept = std::fs::read_dir(&data)
        .unwrap()
        .map(|f| f.unwrap().path())
        .find(|p| p.to_string_lossy().contains("damaged"))
        .unwrap();
    assert_eq!(std::fs::read_to_string(kept).unwrap(), damaged);
}

#[test]
fn a_database_of_a_newer_app_is_left_alone() {
    let e = env();
    e.save(note("Gen", 1, 1, "x"));
    drop(e.core);
    let path = e.tmp.path().join("data/user.db");
    let mut bytes = std::fs::read(&path).unwrap();
    // `user_version` is the four bytes at offset 60 of the header.
    bytes[63] = 9;
    std::fs::write(&path, &bytes).unwrap();
    let core = open(e.tmp.path());
    let err = core.userdata.list(&ItemFilter::default()).unwrap_err();
    assert_eq!(err.code, ErrorCode::UserData);
    assert!(core.userdata.notice().is_none());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn recent_places_are_newest_first_without_repeats_in_the_open_numbering() {
    let e = env();
    let visit = |book: &str, chapter| {
        e.core
            .userdata
            .record_place(&e.core.library, "ASV", &Place::chapter(book, chapter))
            .unwrap();
    };
    for chapter in 1..=60 {
        visit("Ps", chapter);
    }
    visit("Gen", 1);
    visit("Ps", 60);
    let places = e
        .core
        .userdata
        .recent_places(&e.core.library, "ASV")
        .unwrap();
    assert_eq!(places.len(), 50);
    assert_eq!(
        places[..3],
        [
            Place::chapter("Ps", 60),
            Place::chapter("Gen", 1),
            Place::chapter("Ps", 59)
        ]
    );
    assert_eq!(
        e.core
            .userdata
            .recent_places(&e.core.library, "OSHB")
            .unwrap()[0]
            .book,
        "Ps"
    );
}

#[test]
fn a_reference_search_reads_each_item_in_its_own_numbering_too() {
    let e = env();
    let mut hebrew = note("Ps", 51, 3, "made in a Hebrew Bible");
    hebrew.module = "OSHB".into();
    let hebrew = e.save(hebrew);
    // By the reference it was made on, and by the verse it stands for in KJV numbering.
    assert_eq!(e.find("Ps 51:3"), std::slice::from_ref(&hebrew.id));
    assert_eq!(e.find("Ps 51:1"), [hebrew.id]);
}

#[test]
fn a_verse_keeps_one_highlight_across_numberings() {
    // ASV Ps 51:1 is also where the Hebrew title, OSHB Ps 51:1, stands.
    let e = env();
    e.save(item(ItemKind::Highlight, "Ps", 51, 1));
    let mut title = item(ItemKind::Highlight, "Ps", 51, 1);
    title.module = "OSHB".into();
    let title = e.save(title);
    assert_eq!(
        e.all().into_iter().map(|i| i.id).collect::<Vec<_>>(),
        [title.id]
    );
}

#[test]
fn a_file_sqlite_calls_unsupported_is_set_aside() {
    let e = env();
    e.save(note("John", 3, 16, "kept"));
    let path = e.tmp.path().join("data/user.db");
    let mut bytes = std::fs::read(&path).unwrap();
    // The schema format number, at offset 44 of the header: 1 to 4 are known.
    bytes[47] = 9;
    std::fs::write(&path, &bytes).unwrap();
    let again = open(e.tmp.path());
    assert!(again.userdata.notice().is_some());
    assert_eq!(again.userdata.list(&ItemFilter::default()).unwrap(), []);
}
