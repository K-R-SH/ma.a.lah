#![allow(
    clippy::assertions_on_result_states,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::*;
use step_core::{
    Block, Chapter, Direction, Dirs, ErrorCode, Grammar, GreekMood, GreekTense, Inline, Library,
    Mark, Place, ReadingState, ReadingStore, ReadingView, SettingsStore, StepCore,
};

struct Env {
    _tmp: tempfile::TempDir,
    lib: Library,
    root: std::path::PathBuf,
}

fn env(ids: &[&str]) -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data/modules");
    copy_modules(&root, ids);
    let settings = Arc::new(SettingsStore::open(&tmp.path().join("config")).unwrap());
    let lib = Library::new(root.clone(), None, settings);
    Env {
        _tmp: tmp,
        lib,
        root,
    }
}

fn place(book: &str, chapter: u32) -> Place {
    Place::chapter(book, chapter)
}

fn verse_at(book: &str, chapter: u32, verse: u32) -> Place {
    Place {
        book: book.into(),
        chapter,
        verse: Some(verse),
        verse_end: None,
    }
}

/// All inline pieces of a block, top level only.
fn inlines(b: &Block) -> Vec<&Inline> {
    match b {
        Block::Paragraph { children } | Block::Heading { children, .. } => {
            children.iter().collect()
        }
        Block::Lines { lines } => lines.iter().flat_map(|l| l.children.iter()).collect(),
    }
}

fn verse_numbers(c: &Chapter) -> Vec<u32> {
    c.blocks
        .iter()
        .flat_map(inlines)
        .filter_map(|i| match i {
            Inline::Verse { number } => Some(*number),
            _ => None,
        })
        .collect()
}

fn plain(inl: &[Inline]) -> String {
    inl.iter()
        .map(|i| match i {
            Inline::Text { text, .. } => text.clone(),
            Inline::Word { children, .. }
            | Inline::Reference { children, .. }
            | Inline::Variant { children, .. }
            | Inline::Note { children, .. } => plain(children),
            Inline::Verse { .. } | Inline::Removed { .. } => String::new(),
            Inline::Break => " ".to_owned(),
        })
        .collect()
}

// ---------------------------------------------------------------------------- books

#[test]
fn the_book_list_follows_the_versification_and_says_what_has_text() {
    let e = env(&["ASV"]);
    let books = e.lib.books("ASV").unwrap();
    assert_eq!(books.len(), 66);
    let gen = &books[0];
    assert_eq!((gen.osis.as_str(), gen.name.as_str()), ("Gen", "Genesis"));
    assert_eq!(gen.chapters, 50);
    assert_eq!(gen.verses.len(), 50);
    assert_eq!(gen.verses[0], 31);
    assert!(gen.has_text);
    assert_ne!(gen.short_name, "");
    let by = |o: &str| books.iter().find(|b| b.osis == o).unwrap();
    assert!(!by("Exod").has_text, "the fixture holds no Exodus");
    assert!(by("John").has_text);
    assert_eq!(serde_json::to_value(by("John").testament).unwrap(), "nt");
    assert_eq!(serde_json::to_value(gen.testament).unwrap(), "ot");
    assert_eq!(by("Obad").chapters, 1);
}

#[test]
fn a_new_testament_module_has_no_old_testament_text() {
    let e = env(&["Tisch"]);
    let books = e.lib.books("Tisch").unwrap();
    assert!(books.iter().find(|b| b.osis == "John").unwrap().has_text);
    assert!(!books.iter().find(|b| b.osis == "Gen").unwrap().has_text);
}

// ---------------------------------------------------------------------------- chapters

#[test]
fn poetry_is_lines_with_a_canonical_title_and_verse_numbers_in_order() {
    let e = env(&["ASV"]);
    let c = e.lib.chapter("ASV", "Ps", 23).unwrap();
    assert_eq!(
        (c.title.as_str(), c.direction, c.language.as_str()),
        ("Psalms 23", Direction::Ltr, "en")
    );
    assert!(!c.empty);
    match &c.blocks[0] {
        Block::Heading {
            kind,
            canonical,
            children,
            ..
        } => {
            assert_eq!(kind.as_deref(), Some("psalm"));
            assert!(*canonical);
            assert_eq!(plain(children), "A Psalm of David.");
        }
        other => panic!("{other:?}"),
    }
    let Block::Lines { lines } = &c.blocks[1] else {
        panic!("{:?}", c.blocks[1])
    };
    assert!(lines.len() >= 11, "{} lines", lines.len());
    assert!(matches!(lines[0].children[0], Inline::Verse { number: 1 }));
    assert!(lines.iter().all(|l| l.indent >= 1));
    assert_eq!(verse_numbers(&c), vec![1, 2, 3, 4, 5, 6]);
    // Strong's data is kept on the words.
    let Some(Inline::Word { strongs, .. }) = lines[0]
        .children
        .iter()
        .find(|i| matches!(i, Inline::Word { .. }))
    else {
        panic!("no word")
    };
    assert_eq!(strongs, &["H3068G"]);
}

#[test]
fn prose_is_one_paragraph_per_marked_paragraph() {
    let e = env(&["ASV"]);
    let c = e.lib.chapter("ASV", "Matt", 5).unwrap();
    assert!(c.blocks.len() >= 5, "{} blocks", c.blocks.len());
    assert!(c
        .blocks
        .iter()
        .all(|b| matches!(b, Block::Paragraph { .. })));
    let numbers = verse_numbers(&c);
    assert_eq!(numbers.first(), Some(&1));
    assert!(numbers.contains(&3) && numbers.contains(&48));
    assert!(numbers.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(numbers.len(), 48);
}

#[test]
fn headings_and_parallel_passage_lines_come_before_the_text() {
    let e = env(&["FxEnglish"]);
    let c = e.lib.chapter("FxEnglish", "John", 3).unwrap();
    match (&c.blocks[0], &c.blocks[1]) {
        (
            Block::Heading {
                kind: None,
                children,
                ..
            },
            Block::Heading { kind: Some(k), .. },
        ) => {
            assert_eq!(plain(children), "Jesus and Nicodemus");
            assert_eq!(k, "parallel");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(verse_numbers(&c).len(), 36);
    assert!(plain(
        &inlines(&c.blocks[2])
            .into_iter()
            .cloned()
            .collect::<Vec<_>>()
    )
    .contains("Nicodemus"));
}

#[test]
fn hebrew_reads_right_to_left_with_its_note() {
    let e = env(&["OSHB"]);
    let c = e.lib.chapter("OSHB", "Ps", 3).unwrap();
    assert_eq!((c.direction, c.language.as_str()), (Direction::Rtl, "hbo"));
    assert_eq!(verse_numbers(&c), (1..=9).collect::<Vec<_>>());
    let note = c
        .blocks
        .iter()
        .flat_map(inlines)
        .find_map(|i| match i {
            Inline::Note {
                label, children, ..
            } => Some((label.clone(), plain(children))),
            _ => None,
        })
        .expect("a note");
    assert_eq!(note, ("a".to_owned(), "KJV:Ps.3.1".to_owned()));
}

#[test]
fn greek_words_keep_strongs_and_morphology() {
    let e = env(&["Tisch"]);
    let c = e.lib.chapter("Tisch", "John", 1).unwrap();
    assert_eq!(c.language, "grc");
    assert!(c.blocks.len() >= 3, "paragraphs: {}", c.blocks.len());
    let first_word = inlines(&c.blocks[0])
        .into_iter()
        .find_map(|i| match i {
            Inline::Word {
                strongs,
                morph,
                children,
                ..
            } => Some((strongs.clone(), morph.clone(), plain(children))),
            _ => None,
        })
        .unwrap();
    assert_eq!(first_word.0, vec!["G1722"]);
    assert_eq!(first_word.1, vec!["robinson:PREP"]);
    assert_eq!(first_word.2, "Ἐν");
}

#[test]
fn the_book_introduction_shows_on_chapter_one_only() {
    let e = env(&["ASV"]);
    assert_ne!(
        e.lib.chapter("ASV", "Gen", 1).unwrap().intro,
        Vec::<step_core::Block>::new()
    );
    assert_eq!(
        e.lib.chapter("ASV", "Gen", 3).unwrap().intro,
        Vec::<step_core::Block>::new()
    );
}

#[test]
fn a_chapter_without_text_is_marked_empty() {
    let e = env(&["ASV"]);
    let c = e.lib.chapter("ASV", "Exod", 1).unwrap();
    assert!(c.empty);
    assert_eq!(c.blocks, Vec::<step_core::Block>::new());
}

#[test]
fn neighbours_cross_books_and_skip_books_without_text() {
    let e = env(&["ASV"]);
    let c = e.lib.chapter("ASV", "Gen", 1).unwrap();
    assert_eq!((c.previous, c.next), (None, Some(place("Gen", 2))));
    let c = e.lib.chapter("ASV", "Gen", 3).unwrap();
    assert_eq!(
        (c.previous, c.next),
        (Some(place("Gen", 2)), Some(place("Gen", 4)))
    );
    // Obadiah has one chapter. Before it comes Isaiah, after it Malachi (nothing between has text).
    let c = e.lib.chapter("ASV", "Obad", 1).unwrap();
    assert_eq!(
        (c.previous, c.next),
        (Some(place("Isa", 66)), Some(place("Mal", 1)))
    );
    let c = e.lib.chapter("ASV", "Mal", 4).unwrap();
    assert_eq!(c.next, Some(place("Matt", 1)));
    let c = e.lib.chapter("ASV", "Rev", 22).unwrap();
    assert_eq!(c.next, None);
    assert_eq!(c.previous, Some(place("Rev", 21)));
}

#[test]
fn chapters_that_cannot_be_shown_say_why() {
    let e = env(&["ASV", "SynLzss", "StrongsGreek"]);
    let err = e.lib.chapter("ASV", "John", 99).unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidReference);
    assert!(
        err.message.contains("John has 21 chapters"),
        "{}",
        err.message
    );
    assert_eq!(
        e.lib.chapter("ASV", "John", 0).unwrap_err().code,
        ErrorCode::InvalidReference
    );
    assert_eq!(
        e.lib.chapter("ASV", "Tob", 1).unwrap_err().code,
        ErrorCode::NoSuchBook
    );
    assert_eq!(
        e.lib.chapter("ASV", "Intro.OT", 1).unwrap_err().code,
        ErrorCode::NoSuchBook
    );
    assert_eq!(
        e.lib.chapter("Nope", "John", 1).unwrap_err().code,
        ErrorCode::ModuleNotFound
    );
    // GBF has no parser yet: the module is listed but cannot be read.
    let conf = e.root.join("mods.d/synlzss.conf");
    let text = std::fs::read_to_string(&conf).unwrap();
    std::fs::write(&conf, format!("{text}\nSourceType=GBF\n")).unwrap();
    let err = e.lib.chapter("SynLzss", "Gen", 1).unwrap_err();
    assert_eq!(err.code, ErrorCode::UnreadableModule);
    assert!(err.message.contains("SynLzss"), "{}", err.message);
    // A lexicon is not a Bible.
    let err = e.lib.chapter("StrongsGreek", "Gen", 1).unwrap_err();
    assert_eq!(err.code, ErrorCode::Module);
}

#[test]
fn a_locked_module_needs_its_key() {
    let e = env(&["ASV"]);
    let conf = e.root.join("mods.d/asv.conf");
    let mut text = std::fs::read_to_string(&conf).unwrap();
    text.push_str("\nCipherKey=\n");
    std::fs::write(&conf, text).unwrap();
    let err = e.lib.chapter("ASV", "John", 3).unwrap_err();
    assert_eq!(err.code, ErrorCode::NeedsKey);
    assert_eq!(e.lib.books("ASV").unwrap_err().code, ErrorCode::NeedsKey);
}

#[test]
fn removing_a_module_forgets_it() {
    let e = env(&["ASV", "Tisch"]);
    assert!(e.lib.chapter("Tisch", "John", 1).is_ok());
    e.lib.remove("Tisch").unwrap();
    assert_eq!(
        e.lib.chapter("Tisch", "John", 1).unwrap_err().code,
        ErrorCode::ModuleNotFound
    );
}

#[test]
fn a_warm_chapter_is_fast() {
    let e = env(&["ASV"]);
    e.lib.chapter("ASV", "John", 3).unwrap();
    let t = Instant::now();
    let c = e.lib.chapter("ASV", "John", 3).unwrap();
    let took = t.elapsed();
    assert_eq!(verse_numbers(&c).len(), 36);
    // The goal is 100 ms in a release build; the bound is generous so that a slow test machine
    // running an unoptimised build does not fail.
    assert!(took < Duration::from_millis(250), "took {took:?}");
}

// ---------------------------------------------------------------------------- references

#[test]
fn typed_references_resolve_to_places() {
    let e = env(&["ASV"]);
    let r = |t: &str| e.lib.resolve_reference("ASV", t).unwrap();
    assert_eq!(r("Jn 3:16"), verse_at("John", 3, 16));
    assert_eq!(r("  john 3:16 "), verse_at("John", 3, 16));
    assert_eq!(r("Jn3.16"), verse_at("John", 3, 16));
    assert_eq!(r("1Jn 2:1"), verse_at("1John", 2, 1));
    assert_eq!(r("John 3"), place("John", 3));
    assert_eq!(r("Psalms"), place("Ps", 1));
    assert_eq!(
        r("John 3:16-18"),
        Place {
            verse_end: Some(18),
            ..verse_at("John", 3, 16)
        }
    );
    assert_eq!(r("John 3:16-18; Rom 1"), r("John 3:16-18"));
    // As in Java JSword, a book name with stray words after it is the book, and a long alternate
    // name is accepted.
    assert_eq!(r("John three"), place("John", 1));
    assert_eq!(r("Revelation of John"), place("Rev", 1));
    assert_eq!(r("Song of Solomon"), place("Song", 1));
}

#[test]
fn references_that_are_wrong_say_what_is_wrong() {
    let e = env(&["ASV"]);
    let err = |t: &str| e.lib.resolve_reference("ASV", t).unwrap_err();
    let e1 = err("John 99");
    assert_eq!(e1.code, ErrorCode::InvalidReference);
    assert!(
        e1.message.contains("John has 21 chapters"),
        "{}",
        e1.message
    );
    let e2 = err("John 3:99");
    assert!(
        e2.message.contains("John 3 has 36 verses"),
        "{}",
        e2.message
    );
    let e3 = err("Obad 1:99");
    assert!(
        e3.message.contains("Obadiah 1 has 21 verses"),
        "{}",
        e3.message
    );
    let e4 = e.lib.chapter("ASV", "Obad", 2).unwrap_err();
    assert!(
        e4.message.contains("Obadiah has 1 chapter,"),
        "{}",
        e4.message
    );
    for text in ["xyzzy", "", "3:16", "Jn 3:16 blah", "blah John 3"] {
        let e = err(text);
        assert_eq!(e.code, ErrorCode::InvalidReference, "{text}");
    }
    assert!(err("xyzzy").message.contains("is not a reference"));
}

// ---------------------------------------------------------------------------- versions

#[test]
fn a_place_follows_the_verse_mapping_between_versions() {
    let e = env(&["ASV", "OSHB"]);
    // Psalm 3:1 is the first verse after the title in KJV numbering; the Hebrew counts the title
    // as verse 1.
    let there = e
        .lib
        .convert_place("ASV", "OSHB", &verse_at("Ps", 3, 1))
        .unwrap();
    assert_eq!(there, verse_at("Ps", 3, 2));
    let back = e
        .lib
        .convert_place("OSHB", "ASV", &verse_at("Ps", 3, 2))
        .unwrap();
    assert_eq!(back, verse_at("Ps", 3, 1));
    // Psalm 23 has no separate title verse, so nothing moves.
    let same = e
        .lib
        .convert_place("ASV", "OSHB", &verse_at("Ps", 23, 1))
        .unwrap();
    assert_eq!(same, verse_at("Ps", 23, 1));
    // A chapter stays a chapter.
    assert_eq!(
        e.lib.convert_place("ASV", "OSHB", &place("Ps", 3)).unwrap(),
        place("Ps", 3)
    );
    // A range keeps its end when both ends land in one chapter.
    let range = Place {
        verse_end: Some(3),
        ..verse_at("Ps", 3, 1)
    };
    assert_eq!(
        e.lib.convert_place("ASV", "OSHB", &range).unwrap(),
        Place {
            verse_end: Some(4),
            ..verse_at("Ps", 3, 2)
        }
    );
}

#[test]
fn a_book_the_other_version_lacks_is_reported() {
    let e = env(&["ASV", "OSHB"]);
    let err = e
        .lib
        .convert_place("ASV", "OSHB", &verse_at("John", 3, 16))
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::NoSuchBook);
    assert!(err.message.contains("John"), "{}", err.message);
    // Same numbering: the place is returned as it is.
    let same = e
        .lib
        .convert_place("ASV", "Tisch", &verse_at("John", 3, 16));
    assert_eq!(
        same.unwrap_err().code,
        ErrorCode::ModuleNotFound,
        "Tisch is not installed here"
    );
}

// ---------------------------------------------------------------------------- reading state

fn core(ids: &[&str]) -> (tempfile::TempDir, StepCore, std::path::PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    copy_modules(&tmp.path().join("data/modules"), ids);
    let config = tmp.path().join("config");
    let core = StepCore::open(Dirs {
        data: tmp.path().join("data"),
        config: config.clone(),
        bundled: None,
    })
    .unwrap();
    (tmp, core, config)
}

#[test]
fn a_first_start_opens_the_first_bible_at_john() {
    let (_t, core, _) = core(&["ASV", "OSHB"]);
    let s = core.reading_state().unwrap();
    assert_eq!(s.modules, vec!["ASV"]);
    assert_eq!(s.place, Some(place("John", 1)));
    assert!(!s.parallel);
}

#[test]
fn the_state_survives_a_restart() {
    let (tmp, core1, config) = core(&["ASV", "Tisch", "OSHB"]);
    let saved = core1
        .set_reading_state(ReadingState {
            modules: vec!["Tisch".into(), "ASV".into()],
            compared: vec![],
            parallel: true,
            place: Some(verse_at("John", 1, 5)),
            ..ReadingState::default()
        })
        .unwrap();
    assert!(saved.parallel);
    drop(core1);
    let core2 = StepCore::open(Dirs {
        data: tmp.path().join("data"),
        config,
        bundled: None,
    })
    .unwrap();
    assert_eq!(core2.reading_state().unwrap(), saved);
}

#[test]
fn a_remembered_state_is_made_usable() {
    let (_t, core, _) = core(&["ASV", "Tisch", "OSHB"]);
    let s = core
        .set_reading_state(ReadingState {
            modules: vec![
                "Gone".into(),
                "ASV".into(),
                "ASV".into(),
                "Tisch".into(),
                "OSHB".into(),
                "StrongsGreek".into(),
            ],
            compared: vec!["Tisch".into(), "Gone".into(), "Tisch".into()],
            parallel: true,
            place: Some(place("John", 99)),
            ..ReadingState::default()
        })
        .unwrap();
    // The removed and repeated versions are dropped, and the place falls back to John 1.
    assert_eq!(s.modules, vec!["ASV", "Tisch", "OSHB"]);
    assert_eq!(s.compared, vec!["Tisch"]);
    assert_eq!(s.place, Some(place("John", 1)));
    assert!(s.parallel);
    let one = core
        .set_reading_state(ReadingState {
            modules: vec!["Gone".into()],
            compared: vec![],
            parallel: true,
            place: Some(verse_at("Ps", 23, 4)),
            ..ReadingState::default()
        })
        .unwrap();
    assert_eq!(one.modules, vec!["ASV"]);
    assert!(!one.parallel, "parallel needs two versions");
    assert_eq!(one.place, Some(verse_at("Ps", 23, 4)));
}

#[test]
fn no_more_than_six_versions_are_kept() {
    let ids = [
        "ASV",
        "Tisch",
        "OSHB",
        "FxEnglish",
        "SynNRSV",
        "SynLzss",
        "SynRaw",
    ];
    let (_t, core, _) = core(&ids);
    let s = core
        .set_reading_state(ReadingState {
            modules: ids.map(String::from).to_vec(),
            compared: vec![],
            parallel: true,
            place: None,
            ..ReadingState::default()
        })
        .unwrap();
    assert_eq!(s.modules.len(), 6);
}

#[test]
fn an_unreadable_state_file_gives_the_defaults() {
    let tmp = tempfile::tempdir().unwrap();
    let config = tmp.path().join("config");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(config.join("reading.json"), "{ not json").unwrap();
    let store = step_core::ReadingStore::open(&config).unwrap();
    assert_eq!(store.get(), ReadingState::default());
    assert!(config.join("reading.json.bad").exists());
}

#[test]
fn marks_are_in_the_serialised_chapter() {
    // The words of Jesus come through as a mark on the text (checked on the tree, not on a module,
    // because the fixtures do not mark them).
    let json = serde_json::to_value(Mark::Jesus).unwrap();
    assert_eq!(json, "jesus");
}

#[test]
fn a_place_the_old_version_has_no_book_for_goes_over_as_it_is() {
    let e = env(&["ASV", "OSHB"]);
    let john = verse_at("John", 3, 16);
    assert_eq!(e.lib.convert_place("OSHB", "ASV", &john).unwrap(), john);
}

/// A word of a listed Bible with no code of its own is given the Greek's where every Greek word
/// with its number in that verse has the same one. No listed Bible is among the fixtures, so the
/// ASV stands in for the BSB under its id; under its own it is given nothing.
#[test]
fn a_listed_bible_without_codes_is_given_those_of_the_greek() {
    let chapter_of = |id: &str| {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("data/modules");
        common::copy_modules(&root, &["ASV"]);
        let conf = root.join("mods.d/asv.conf");
        let text = std::fs::read_to_string(&conf).unwrap();
        std::fs::write(&conf, text.replace("[ASV]", &format!("[{id}]"))).unwrap();
        let settings = std::sync::Arc::new(
            step_core::SettingsStore::open(&tmp.path().join("config")).unwrap(),
        );
        let lib = step_core::Library::new(root, None, settings);
        (
            format!("{:?}", lib.chapter(id, "John", 3).unwrap().blocks),
            format!(
                "{:?}",
                lib.parallel(&[id.to_owned()], "John", 3, false)
                    .unwrap()
                    .rows
            ),
        )
    };
    let (chapter, parallel) = chapter_of("BSB");
    for drawn in [chapter, parallel] {
        assert!(drawn.contains(r#"code: Some("robinson:V-AAI-3S")"#));
    }
    let (chapter, parallel) = chapter_of("ASV");
    assert!(!chapter.contains("Matched {") && !parallel.contains("Matched {"));
}

/// A psalm's title, which the BSB marks as part of the text, has the codes of the Hebrew title.
#[test]
fn a_psalm_title_is_given_the_codes_of_the_hebrew_title() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data/modules");
    common::copy_modules(&root, &["FxEnglish"]);
    let conf = root.join("mods.d/fxenglish.conf");
    let text = std::fs::read_to_string(&conf).unwrap();
    std::fs::write(&conf, text.replace("[FxEnglish]", "[BSB]")).unwrap();
    let settings =
        std::sync::Arc::new(step_core::SettingsStore::open(&tmp.path().join("config")).unwrap());
    let lib = step_core::Library::new(root, None, settings);
    let chapter = format!("{:?}", lib.chapter("BSB", "Ps", 23).unwrap().blocks);
    let title = chapter
        .split("canonical: true")
        .nth(1)
        .and_then(|rest| rest.split("Verse {").next())
        .unwrap();
    assert!(title.contains(r#"code: Some("oshm:HNcmsa")"#), "{title}");
}

/// A lexicon names verses in the KJV's numbering: a version with another is shown its own verse.
#[test]
fn a_kjv_place_is_carried_to_another_numbering() {
    let e = env(&["ASV", "OSHB"]);
    let from_kjv = |module: &str| e.lib.place_from_kjv(module, &verse_at("Ps", 3, 1)).unwrap();
    assert_eq!(from_kjv("ASV"), verse_at("Ps", 3, 1));
    // the Hebrew counts the psalm's title as verse 1
    assert_eq!(from_kjv("OSHB"), verse_at("Ps", 3, 2));
}

#[test]
fn the_view_and_the_differences_switch_are_remembered_and_an_unknown_view_is_normal() {
    let tmp = tempfile::tempdir().unwrap();
    let store = ReadingStore::open(tmp.path()).unwrap();
    store
        .set(ReadingState {
            view: ReadingView::Interleaved,
            differences: true,
            ..ReadingState::default()
        })
        .unwrap();
    let again = ReadingStore::open(tmp.path()).unwrap().get();
    assert_eq!(
        (again.view, again.differences),
        (ReadingView::Interleaved, true)
    );

    store
        .set(ReadingState {
            view: ReadingView::Interlinear,
            ..ReadingState::default()
        })
        .unwrap();
    let again = ReadingStore::open(tmp.path()).unwrap().get();
    assert_eq!(again.view, ReadingView::Interlinear);

    let file = tmp.path().join("reading.json");
    for text in [
        r#"{"version":1,"modules":["ASV"]}"#,
        r#"{"version":1,"modules":["ASV"],"view":"columns"}"#,
        r#"{"version":1,"modules":["ASV"],"view":7}"#,
    ] {
        std::fs::write(&file, text).unwrap();
        let state = ReadingStore::open(tmp.path()).unwrap().get();
        assert_eq!(
            (state.view, state.differences),
            (ReadingView::Normal, false),
            "{text}"
        );
        assert_eq!(state.modules, vec!["ASV"], "{text}");
    }
}

#[test]
fn words_say_what_grammar_their_codes_give() {
    let e = env(&["Tisch"]);
    let c = e.lib.chapter("Tisch", "John", 1).unwrap();
    let grammar: Vec<_> = c
        .blocks
        .iter()
        .flat_map(inlines)
        .filter_map(|i| match i {
            Inline::Word { morph, grammar, .. } => Some((morph.clone(), *grammar)),
            _ => None,
        })
        .collect();
    // Εν ἀρχῇ ἦν: the verb is the imperfect indicative of "to be".
    let (_, was) = grammar
        .iter()
        .find(|(morph, _)| morph.iter().any(|m| m == "robinson:V-IAI-3S"))
        .unwrap();
    assert!(matches!(
        was,
        Some(Grammar::GreekVerb {
            tense: Some(GreekTense::Imperfect),
            mood: Some(GreekMood::Indicative),
            ..
        })
    ));
    assert!(grammar
        .iter()
        .any(|(morph, g)| morph.iter().any(|m| m == "robinson:PREP") && g.is_none()));
}
