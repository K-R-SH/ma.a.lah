//! Search over the fixture Bibles: the builds, the queries, and every answer against a plain scan
//! of the same verse texts with a second, independent word splitter.

#![allow(
    clippy::assertions_on_result_states,
    clippy::indexing_slicing,
    clippy::items_after_statements,
    clippy::let_underscore_must_use,
    clippy::unicode_not_nfc,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use jsword_rs::module::discover;
use jsword_rs::storage::FsStorage;
use jsword_rs::sword::Module;
use step_core::search::{fold, verse_text, VerseText};
use step_core::{
    CountScope, Dirs, ErrorCode, IndexEvent, IndexState, Match, Place, Scope, SearchMode,
    SearchQuery, SearchResults, SearchState, SortOrder, StepCore, SubjectResults,
};

const BIBLES: [&str; 3] = ["ASV", "OSHB", "Tisch"];

fn open(dir: &Path, ids: &[&str]) -> StepCore {
    let data = dir.join("data");
    common::copy_modules(&data.join("modules"), ids);
    StepCore::open(Dirs {
        data,
        config: dir.join("config"),
        bundled: None,
    })
    .unwrap()
}

fn ready(core: &StepCore, module: &str) {
    core.search.ensure_index(module, true).unwrap();
    let start = Instant::now();
    while core.search.index_status(module).unwrap().state != IndexState::Ready {
        assert!(start.elapsed() < Duration::from_secs(120), "no index");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn query(module: &str, mode: SearchMode, text: &str, scope: Scope) -> SearchQuery {
    SearchQuery {
        modules: vec![module.to_owned()],
        mode,
        text: text.to_owned(),
        scope,
        sort: SortOrder::Bible,
        forms: false,
        matching: Match::All,
    }
}

fn search(core: &StepCore, module: &str, mode: SearchMode, text: &str) -> SearchResults {
    let q = query(module, mode, text, Scope::All);
    core.search.search(&core.library, &q, 0, u32::MAX).unwrap()
}

/// Every verse of a fixture with its searched text.
fn verses(module: &str) -> Vec<(Place, VerseText)> {
    let storage = Arc::new(FsStorage::new(common::fixtures()));
    let info = discover(storage.as_ref())
        .unwrap()
        .into_iter()
        .find(|i| i.id() == module)
        .unwrap();
    let m = Module::open(storage, &info).unwrap();
    let v11n = m.versification();
    m.entry_ordinals()
        .unwrap()
        .into_iter()
        .filter_map(|o| {
            let (book, chapter, verse) = v11n.decode_ordinal(o);
            let place = Place {
                book: book.to_owned(),
                chapter,
                verse: Some(verse),
                verse_end: None,
            };
            (verse > 0).then(|| (place, verse_text(&m.read_ordinal_doc(o).unwrap())))
        })
        .collect()
}

/// The reference's own word splitter: letters, marks, digits and an apostrophe between letters.
fn reference_words(s: &str) -> Vec<String> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = vec![];
    let mut word = String::new();
    for (i, &c) in cs.iter().enumerate() {
        let mark = ('\u{300}'..='\u{36F}').contains(&c)
            || (('\u{591}'..='\u{5C7}').contains(&c)
                && !['\u{5BE}', '\u{5C0}', '\u{5C3}', '\u{5C6}'].contains(&c));
        let apostrophe = (c == '\'' || c == '’')
            && i > 0
            && i + 1 < cs.len()
            && cs[i - 1].is_alphabetic()
            && cs[i + 1].is_alphabetic();
        if c.is_alphanumeric() || mark || apostrophe {
            word.push(c);
        } else if !word.is_empty() {
            out.push(fold(&word));
            word.clear();
        }
    }
    if !word.is_empty() {
        out.push(fold(&word));
    }
    out
}

fn places(r: &SearchResults) -> Vec<String> {
    r.hits.iter().map(|h| name(&h.key)).collect()
}

fn name(p: &Place) -> String {
    format!("{}.{}.{}", p.book, p.chapter, p.verse.unwrap_or(0))
}

fn scan(texts: &[(Place, VerseText)], sought: &str, phrase: bool) -> Vec<String> {
    let sought = reference_words(sought);
    texts
        .iter()
        .filter(|(_, v)| {
            let words = reference_words(&v.text);
            if phrase {
                words.windows(sought.len()).any(|w| w == sought)
            } else {
                sought.iter().all(|s| words.contains(s))
            }
        })
        .map(|(p, _)| name(p))
        .collect()
}

#[test]
fn every_phrase_and_words_query_equals_a_scan_and_marks_every_hit() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    let asv: &[&str] = &[
        "God so loved",
        "loved the world",
        "the world",
        "to be",
        "in the beginning",
        "born of water",
        "light",
        "world, that",
        "of God",
        "God’s",
        "Jesus said",
        "and the",
        "ye must be born",
    ];
    let tisch: &[&str] = &[
        "εν αρχη",
        "ἐν ἀρχῇ ἦν",
        "ο λογος",
        "ὁ λόγος",
        "και ο λογος",
        "θεος",
        "τον κοσμον",
    ];
    let oshb: &[&str] = &[
        "בראשית ברא",
        "בְּרֵאשִׁ֖ית בָּרָ֣א",
        "ברא אלהים",
        "את השמים",
        "אלהים את",
        "ויאמר אלהים",
        "השמים ואת הארץ",
    ];
    let mut checked = 0;
    for (module, queries) in [("ASV", asv), ("Tisch", tisch), ("OSHB", oshb)] {
        ready(&core, module);
        let texts = verses(module);
        let mut queries: Vec<String> = queries.iter().map(|q| (*q).to_owned()).collect();
        if module == "OSHB" {
            // four phrases from the text itself that cross a maqaf
            let across: Vec<String> = texts
                .iter()
                .filter_map(|(_, v)| {
                    let words: Vec<&str> = v.text.split_whitespace().collect();
                    let at = words.iter().position(|w| w.contains('\u{5BE}'))?;
                    Some(words[at.saturating_sub(1)..(at + 2).min(words.len())].join(" "))
                })
                .take(4)
                .collect();
            queries.extend(across);
        }
        for q in &queries {
            for (mode, phrase) in [(SearchMode::Phrase, true), (SearchMode::Words, false)] {
                let got = search(&core, module, mode, q);
                let want = scan(&texts, q, phrase);
                assert_eq!(places(&got), want, "{module} {mode:?} {q}");
                assert_eq!(got.total as usize, want.len());
                for hit in &got.hits {
                    assert!(
                        hit.texts[0].text.iter().any(|p| p.marked),
                        "{module} {q} {} has no mark",
                        name(&hit.key)
                    );
                }
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 31);
}

#[test]
fn strongs_queries_equal_a_scan_of_the_tagged_words() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    for (module, queries) in [
        ("ASV", vec!["G25", "G3056", "G2316 G25", "H430", "H07225"]),
        ("OSHB", vec!["H430", "H1254", "H776 H8064"]),
    ] {
        ready(&core, module);
        let texts = verses(module);
        for q in queries {
            let want: Vec<String> = texts
                .iter()
                .filter(|(_, v)| {
                    q.split(' ').all(|sought| {
                        let sought = sought.replace("H0", "H");
                        v.tagged
                            .iter()
                            .flat_map(|(_, n)| n)
                            .any(|n| n.to_string() == sought || n.entry().to_string() == sought)
                    })
                })
                .map(|(p, _)| name(p))
                .collect();
            let got = search(&core, module, SearchMode::Strongs, q);
            assert_eq!(places(&got), want, "{module} {q}");
            assert!(got
                .hits
                .iter()
                .all(|h| h.texts[0].text.iter().any(|p| p.marked)));
            assert_eq!(got.strongs_matches, Vec::<step_core::StrongsMatch>::new());
        }
    }
}

#[test]
fn a_search_without_an_index_builds_one_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    common::copy_modules(&data.join("modules"), &["ASV"]);
    let core = StepCore::open(Dirs {
        data: data.clone(),
        config: dir.path().join("config"),
        bundled: None,
    })
    .unwrap();
    let (send, receive) = mpsc::channel();
    core.search.on_event(move |e| {
        let _ = send.send(e);
    });
    let first = search(&core, "ASV", SearchMode::Words, "light");
    assert_eq!(first.state, SearchState::Building);
    assert_eq!(first.hits, Vec::<step_core::Hit>::new());
    let mut progressed = false;
    loop {
        match receive.recv_timeout(Duration::from_secs(120)).unwrap() {
            IndexEvent::Progress {
                module,
                done,
                total,
            } => {
                assert_eq!(module, "ASV");
                assert!(done <= total);
                progressed = true;
            }
            IndexEvent::Done { module, error } => {
                assert_eq!((module.as_str(), error), ("ASV", None));
                break;
            }
        }
    }
    assert!(progressed);
    let after = search(&core, "ASV", SearchMode::Words, "light");
    assert_eq!(after.state, SearchState::Ready);
    assert!(after.total > 0);
    let status = core.search.index_status("ASV").unwrap();
    assert_eq!(status.has_strongs_data, Some(true));

    // A damaged index is built again without a fuss.
    let folder = data.join("indexes/ASV");
    let index = fs::read_dir(&folder)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    for file in fs::read_dir(&index).unwrap() {
        let path = file.unwrap().path();
        if path.file_name().unwrap() != "built.json" {
            fs::write(path, b"junk").unwrap();
        }
    }
    let damaged = search(&core, "ASV", SearchMode::Words, "light");
    assert_eq!(damaged.state, SearchState::Building);
    ready(&core, "ASV");
    assert_eq!(search(&core, "ASV", SearchMode::Words, "light"), after);
}

#[test]
fn changed_and_removed_modules_lose_their_indexes() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &["ASV", "Tisch"]);
    let data = dir.path().join("data");
    // an index left by older files, and a build a crash left half done
    let stale = data.join("indexes/ASV/0000000000000000-v1");
    let half = data.join("indexes/ASV/1111111111111111-v1.tmp");
    fs::create_dir_all(&stale).unwrap();
    fs::create_dir_all(&half).unwrap();
    fs::create_dir_all(data.join("indexes/Gone/x")).unwrap();
    core.search.sync().unwrap();
    ready(&core, "ASV");
    ready(&core, "Tisch");
    assert!(!stale.exists() && !half.exists() && !data.join("indexes/Gone").exists());
    // the files of a module change: it gets a new index, and the old one goes
    let index_of = || {
        let mut names = fs::read_dir(data.join("indexes/ASV")).unwrap();
        let name = names.next().unwrap().unwrap().file_name();
        assert!(names.next().is_none());
        name
    };
    let before = index_of();
    let conf = data.join("modules/mods.d/asv.conf");
    let text = fs::read_to_string(&conf).unwrap();
    fs::write(&conf, format!("{text}\nAbout=Replaced.\n")).unwrap();
    core.search.sync().unwrap();
    ready(&core, "ASV");
    assert_ne!(index_of(), before);

    core.library.remove("Tisch").unwrap();
    assert!(!data.join("indexes/Tisch").exists());
    assert_eq!(
        core.search.index_status("Tisch").unwrap_err().code,
        ErrorCode::ModuleNotFound
    );
}

#[test]
fn closing_the_app_stops_a_build() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    for module in BIBLES {
        core.search.ensure_index(module, false).unwrap();
    }
    let start = Instant::now();
    drop(core);
    assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn scopes_pages_and_messages() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    for module in BIBLES {
        ready(&core, module);
    }
    let run = |module, mode, text, scope, offset, limit| {
        let q = query(module, mode, text, scope);
        core.search.search(&core.library, &q, offset, limit)
    };
    let range = |t: &str| Scope::Range { text: t.to_owned() };
    let words = SearchMode::Words;

    let all = run("ASV", words, "God", Scope::All, 0, 10_000).unwrap();
    let old = run("ASV", words, "God", Scope::OldTestament, 0, 10_000).unwrap();
    let new = run("ASV", words, "God", Scope::NewTestament, 0, 10_000).unwrap();
    assert_eq!(all.total, old.total + new.total);
    let john = run("ASV", words, "God", range("John"), 0, 10_000).unwrap();
    assert!(!john.hits.is_empty() && john.hits.iter().all(|h| h.key.book == "John"));
    let page = run("ASV", words, "God", Scope::All, 5, 5).unwrap();
    assert_eq!(page.total, all.total);
    assert_eq!(places(&page), places(&all)[5..10]);
    // The matches are counted over the same first verses whatever page is shown.
    assert_eq!(page.strongs_matches, all.strongs_matches);

    let note = run("Tisch", words, "θεος", Scope::OldTestament, 0, 10).unwrap();
    assert_eq!(note.total, 0);
    assert!(note.scope_note.unwrap().contains("Old Testament"));
    for bad in ["Hezekiah 3", "Gen"] {
        let e = run("Tisch", words, "θεος", range(bad), 0, 10).unwrap_err();
        assert_eq!(e.code, ErrorCode::InvalidScope, "{bad}");
        assert!(e.message.contains("New Testament"), "{}", e.message);
    }
    let e = run("ASV", SearchMode::Strongs, "25", Scope::All, 0, 10).unwrap_err();
    assert_eq!(e.code, ErrorCode::BadStrongsNumber);
    assert!(e.message.contains("G (Greek) or H (Hebrew)"));
    for (mode, text) in [
        (words, "  ,;! "),
        (SearchMode::Phrase, ""),
        (SearchMode::Strongs, " "),
    ] {
        let r = run("ASV", mode, text, Scope::All, 0, 10).unwrap();
        assert_eq!((r.state, r.total), (SearchState::Ready, 0));
    }
}

#[test]
fn relevance_puts_the_best_match_first() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    ready(&core, "ASV");
    ready(&core, "Tisch");
    let run = |module, mode, text, scope, sort, offset, limit| {
        let q = SearchQuery {
            sort,
            ..query(module, mode, text, scope)
        };
        core.search
            .search(&core.library, &q, offset, limit)
            .unwrap()
    };
    let words = SearchMode::Words;
    let by = |sort| run("ASV", words, "God", Scope::All, sort, 0, u32::MAX);
    let bible = by(SortOrder::Bible);
    let best = by(SortOrder::Relevance);
    assert_eq!(best.total, bible.total);
    assert_ne!(places(&best), places(&bible));
    let sorted = |r: &SearchResults| {
        let mut p = places(r);
        p.sort();
        p
    };
    assert_eq!(sorted(&best), sorted(&bible));
    assert_eq!(best.strongs_matches, bible.strongs_matches);
    // The first verse says the word more often than the last.
    let says = |h: &step_core::Hit| h.texts[0].text.iter().filter(|m| m.marked).count();
    assert!(says(&best.hits[0]) > says(best.hits.last().unwrap()));

    let page = run("ASV", words, "God", Scope::All, SortOrder::Relevance, 5, 5);
    assert_eq!(places(&page), places(&best)[5..10]);
    let john = Scope::Range {
        text: "John".to_owned(),
    };
    let john = run("ASV", words, "God", john, SortOrder::Relevance, 0, u32::MAX);
    assert!(!john.hits.is_empty() && john.hits.iter().all(|h| h.key.book == "John"));
    // A Strong's search stays in Bible order.
    let number = |sort| run("Tisch", SearchMode::Strongs, "G26", Scope::All, sort, 0, 20);
    assert_eq!(
        places(&number(SortOrder::Relevance)),
        places(&number(SortOrder::Bible))
    );
}

/// The app sends a group of books as a list: a range would follow the Bible's own book order.
#[test]
fn a_list_of_books_is_those_books_in_a_hebrew_bible() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &["OSHB"]);
    ready(&core, "OSHB");
    let found = |list: &str| -> BTreeSet<String> {
        let scope = Scope::Range {
            text: list.to_owned(),
        };
        let q = query("OSHB", SearchMode::Words, "יהוה", scope);
        let r = core.search.search(&core.library, &q, 0, u32::MAX).unwrap();
        r.hits.into_iter().map(|h| h.key.book).collect()
    };
    // The fixture has chapters of Genesis, Psalms, Isaiah, Joel and Malachi.
    assert_eq!(found("Job;Ps;Prov;Eccl;Song"), ["Ps".to_owned()].into());
    let prophets = found("Isa;Jer;Lam;Ezek;Dan;Hos;Joel;Mal");
    assert_eq!(prophets, ["Isa", "Joel", "Mal"].map(str::to_owned).into());
}

/// The words of a verse, folded as the index folds them.
fn folded(v: &VerseText) -> Vec<String> {
    reference_words(&v.text)
}

#[test]
fn words_mode_syntax_equals_a_scan() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    ready(&core, "ASV");
    let texts = verses("ASV");
    let has = |w: &[String], s: &str| w.iter().any(|w| w == s);
    let next = |w: &[String], a: &str, b: &str| w.windows(2).any(|p| p[0] == a && p[1] == b);
    let starts = |w: &[String], s: &str| w.iter().any(|w| w.starts_with(s));
    type Rule<'a> = Box<dyn Fn(&[String]) -> bool + 'a>;
    let cases: [(&str, Rule<'_>); 12] = [
        (
            "God -of-Go*",
            Box::new(|w| {
                has(w, "god") && !w.windows(2).any(|p| p[0] == "of" && p[1].starts_with("go"))
            }),
        ),
        (
            "loved OR of-God world",
            Box::new(|w| (has(w, "loved") || next(w, "of", "god")) && has(w, "world")),
        ),
        (
            "the-wor*d OR loved",
            Box::new(|w| {
                has(w, "loved")
                    || w.windows(2)
                        .any(|p| p[0] == "the" && p[1].starts_with("wor") && p[1].ends_with('d'))
            }),
        ),
        (
            "\"the world\" OR \"of God\" loved",
            Box::new(|w| (next(w, "the", "world") || next(w, "of", "god")) && has(w, "loved")),
        ),
        (
            "God -\"of God\" -\"the world\" OR lov*",
            Box::new(|w| {
                has(w, "god")
                    && !next(w, "of", "god")
                    && !next(w, "the", "world")
                    && !starts(w, "lov")
            }),
        ),
        (
            "love -world",
            Box::new(|w| has(w, "love") && !has(w, "world")),
        ),
        (
            "God OR Jesus world",
            Box::new(|w| (has(w, "god") || has(w, "jesus")) && has(w, "world")),
        ),
        ("lov*", Box::new(|w| starts(w, "lov"))),
        (
            "\"the world\" God",
            Box::new(|w| next(w, "the", "world") && has(w, "god")),
        ),
        (
            "God -\"of God\"",
            Box::new(|w| has(w, "god") && !next(w, "of", "god")),
        ),
        (
            "lov* -God -Jesus",
            Box::new(|w| starts(w, "lov") && !has(w, "god") && !has(w, "jesus")),
        ),
        (
            "*eth AND God",
            Box::new(|w| w.iter().any(|w| w.ends_with("eth")) && has(w, "god")),
        ),
    ];
    for (q, rule) in &cases {
        let want: Vec<String> = texts
            .iter()
            .filter(|(_, v)| rule(&folded(v)))
            .map(|(p, _)| name(p))
            .collect();
        assert!(!want.is_empty(), "{q} finds nothing to check");
        let got = search(&core, "ASV", SearchMode::Words, q);
        assert_eq!(places(&got), want, "{q}");
        let ranked = SearchQuery {
            sort: SortOrder::Relevance,
            ..query("ASV", SearchMode::Words, q, Scope::All)
        };
        let ranked = core
            .search
            .search(&core.library, &ranked, 0, u32::MAX)
            .unwrap();
        let sorted = |mut p: Vec<String>| {
            p.sort();
            p
        };
        assert_eq!(sorted(places(&ranked)), sorted(want), "{q} by relevance");
        assert!(
            got.hits
                .iter()
                .all(|h| h.texts[0].text.iter().any(|p| p.marked)),
            "{q}"
        );
    }
    let marked = |q: &str| -> BTreeSet<String> {
        search(&core, "ASV", SearchMode::Words, q)
            .hits
            .into_iter()
            .flat_map(|h| h.texts[0].text.clone())
            .filter(|p| p.marked)
            .map(|p| p.text.to_lowercase())
            .collect()
    };
    assert!(marked("lov*").iter().all(|w| w.starts_with("lov")));
    assert!(marked("lov*").len() > 1);
    assert_eq!(marked("love -world"), ["love".to_owned()].into());
    let q = query("ASV", SearchMode::Words, "-world", Scope::All);
    let e = core.search.search(&core.library, &q, 0, 10).unwrap_err();
    assert_eq!(e.code, ErrorCode::BadQuery);
    // A pattern too large to compile is refused, and the index is left alone.
    let many = "α*".repeat(50);
    let long = format!("light OR {}-bei*", "a".repeat(1500));
    for text in [many, long] {
        let q = query("ASV", SearchMode::Words, &text, Scope::All);
        let e = core.search.search(&core.library, &q, 0, 10).unwrap_err();
        assert_eq!(e.code, ErrorCode::BadQuery, "{text}");
        let status = core.search.index_status("ASV").unwrap();
        assert_eq!(status.state, IndexState::Ready);
    }
    // In Phrase mode the operators are only text.
    assert_eq!(
        search(&core, "ASV", SearchMode::Phrase, "faith OR hope").total,
        0
    );
}

#[test]
fn other_word_forms_match_only_where_asked_and_known() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    ready(&core, "ASV");
    ready(&core, "Tisch");
    let run = |module, mode, text, forms| {
        let q = SearchQuery {
            forms,
            ..query(module, mode, text, Scope::All)
        };
        core.search.search(&core.library, &q, 0, u32::MAX).unwrap()
    };
    let marked = |r: &SearchResults| -> BTreeSet<String> {
        r.hits
            .iter()
            .flat_map(|h| &h.texts[0].text)
            .filter(|p| p.marked)
            .map(|p| p.text.to_lowercase())
            .collect()
    };
    let words = SearchMode::Words;
    let exact = run("ASV", words, "love", false);
    let forms = run("ASV", words, "love", true);
    assert_eq!(marked(&exact), ["love".to_owned()].into());
    assert!(forms.total > exact.total);
    assert!(marked(&forms).contains("loved"), "{:?}", marked(&forms));
    assert!(places(&exact).iter().all(|p| places(&forms).contains(p)));
    // What is quoted, or searched as a phrase, stays exact.
    for (mode, text) in [(words, "\"love\""), (SearchMode::Phrase, "love")] {
        assert_eq!(run("ASV", mode, text, true).total, exact.total, "{text}");
    }
    let without = run("ASV", words, "God -love", true);
    assert!(without
        .hits
        .iter()
        .all(|h| !places(&forms).contains(&name(&h.key))));
    // Ancient Greek has no stemmer: asking for forms changes nothing.
    let greek = |forms| places(&run("Tisch", words, "λογος", forms));
    assert_eq!(greek(true), greek(false));
}

#[test]
fn matches_by_number_and_counts() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &["ASV", "Tisch", "StrongsGreek"]);
    ready(&core, "ASV");
    ready(&core, "Tisch");
    let r = search(&core, "Tisch", SearchMode::Words, "λογος");
    let top = &r.strongs_matches[0];
    assert_eq!(top.number, "G3056");
    assert!(top.headword.is_some() && top.count > 0);
    assert!(r.strongs_matches.len() <= 3);

    let count = core
        .search
        .count_strongs(&core.library, "Tisch", "G3056")
        .unwrap();
    assert_eq!(count.scope, CountScope::Nt);
    assert_eq!(
        count.count,
        search(&core, "Tisch", SearchMode::Strongs, "G3056").total
    );
}

/// Where our answer and Java `JSword`'s differ: module, kind, query, the verses only we find.
/// Each has its reason in `crates/jsword-rs/tests/golden/CHANGES.md`. We never find fewer.
const EXTRA: &[(&str, &str, &str, &[&str])] = &[
    // OSHB's own letter gives way to STEP's, which every `bara` of these verses has.
    ("OSHB", "s:", "H1254a", &["Gen.1.1", "Gen.1.21", "Gen.1.27"]),
    // JSword finds a number only as the module spells it (ASV H7225, OSHB H0430).
    ("ASV", "s:", "H07225", &["Gen.1.1"]),
    (
        "OSHB",
        "s:",
        "H430",
        &[
            "Gen.1.1",
            "Gen.1.10",
            "Gen.1.11",
            "Gen.1.12",
            "Gen.1.14",
            "Gen.1.16",
            "Gen.1.17",
            "Gen.1.18",
            "Gen.1.2",
            "Gen.1.20",
            "Gen.1.21",
            "Gen.1.22",
            "Gen.1.24",
            "Gen.1.25",
            "Gen.1.26",
            "Gen.1.27",
            "Gen.1.28",
            "Gen.1.29",
            "Gen.1.3",
            "Gen.1.31",
            "Gen.1.4",
            "Gen.1.5",
            "Gen.1.6",
            "Gen.1.7",
            "Gen.1.8",
            "Gen.1.9",
            "Isa.53.4",
            "Joel.4.17",
            "Mal.3.14",
            "Mal.3.15",
            "Mal.3.18",
            "Mal.3.8",
            "Ps.3.3",
            "Ps.3.8",
        ],
    ),
    ("OSHB", "s:", "H1254", &["Gen.1.1", "Gen.1.21", "Gen.1.27"]),
    (
        "OSHB",
        "s:",
        "H776 H8064",
        &[
            "Gen.1.1",
            "Gen.1.15",
            "Gen.1.17",
            "Gen.1.20",
            "Gen.1.26",
            "Gen.1.28",
            "Gen.1.30",
            "Joel.4.16",
        ],
    ),
    // JSword does not fold Greek accents and breathings.
    ("Tisch", "p:", "εν αρχη", &["John.1.1", "John.1.2"]),
    ("Tisch", "t:", "εν αρχη", &["John.1.1", "John.1.2"]),
    ("Tisch", "p:", "ο λογος", &["John.1.1", "John.1.14"]),
    ("Tisch", "t:", "ο λογος", &["John.1.1", "John.1.14"]),
    ("Tisch", "p:", "και ο λογος", &["John.1.1", "John.1.14"]),
    ("Tisch", "t:", "και ο λογος", &["John.1.1", "John.1.14"]),
    ("Tisch", "p:", "θεος", &["John.1.1"]),
    ("Tisch", "t:", "θεος", &["John.1.1"]),
    ("Tisch", "p:", "τον κοσμον", &["John.1.9", "Mark.16.15"]),
    ("Tisch", "t:", "τον κοσμον", &["John.1.9", "Mark.16.15"]),
    // A paseq between the words hides the phrase from JSword.
    ("OSHB", "p:", "אלהים את", &["Gen.1.27"]),
    // JSword's query side drops a typed maqaf, joining the two words.
    ("OSHB", "p:", "וְחֹ֖שֶׁךְ עַל־פְּנֵ֣י תְה֑וֹם", &["Gen.1.2"]),
    ("OSHB", "t:", "וְחֹ֖שֶׁךְ עַל־פְּנֵ֣י תְה֑וֹם", &["Gen.1.2"]),
    ("OSHB", "p:", "א֑וֹר וַֽיְהִי־אֽוֹר׃", &["Gen.1.3"]),
    ("OSHB", "t:", "א֑וֹר וַֽיְהִי־אֽוֹר׃", &["Gen.1.3"]),
    ("OSHB", "p:", "אֱלֹהִ֛ים אֶת־הָא֖וֹר כִּי־ט֑וֹב", &["Gen.1.4"]),
    ("OSHB", "t:", "אֱלֹהִ֛ים אֶת־הָא֖וֹר כִּי־ט֑וֹב", &["Gen.1.4"]),
    ("OSHB", "p:", "לָ֑יְלָה וַֽיְהִי־עֶ֥רֶב וַֽיְהִי־בֹ֖קֶר", &["Gen.1.5"]),
    ("OSHB", "t:", "לָ֑יְלָה וַֽיְהִי־עֶ֥רֶב וַֽיְהִי־בֹ֖קֶר", &["Gen.1.5"]),
];

#[test]
fn every_recorded_jsword_query_gives_its_verses_or_a_listed_superset() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    for module in BIBLES {
        ready(&core, module);
    }
    let recorded =
        fs::read_to_string(common::fixtures().join("../golden/fixtures/search.tsv")).unwrap();
    let mut differences = Vec::new();
    let mut checked = 0;
    for line in recorded.lines() {
        let mut fields = line.split('\t');
        let mut next = || fields.next().unwrap_or_default();
        let (module, kind, text, count, ids) = (next(), next(), next(), next(), next());
        let jsword: BTreeSet<&str> = ids.split(',').filter(|i| !i.is_empty()).collect();
        assert_eq!(jsword.len().to_string(), count, "{line}");
        let mode = match kind {
            "p:" => SearchMode::Phrase,
            "t:" => SearchMode::Words,
            _ => SearchMode::Strongs,
        };
        let found = places(&search(&core, module, mode, text));
        let ours: BTreeSet<&str> = found.iter().map(String::as_str).collect();
        let missing: Vec<_> = jsword.difference(&ours).collect();
        let extra: Vec<&str> = ours.difference(&jsword).copied().collect();
        let listed = EXTRA
            .iter()
            .find(|(m, k, t, _)| (*m, *k, *t) == (module, kind, text))
            .map_or(&[][..], |(_, _, _, e)| *e);
        if !missing.is_empty() || extra != listed {
            differences.push(format!(
                "{module} {kind}{text}: jsword {count}, missing {missing:?}, extra {extra:?}"
            ));
        }
        checked += 1;
    }
    assert!(checked >= 70, "{checked}");
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn a_build_that_fails_is_reported_until_asked_to_try_again() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &["ASV"]);
    // a file where the indexes' folder belongs
    let blocker = dir.path().join("data/indexes");
    fs::write(&blocker, "").unwrap();
    let (send, receive) = mpsc::channel();
    core.search.on_event(move |e| {
        let _ = send.send(e);
    });
    core.search.ensure_index("ASV", true).unwrap();
    let IndexEvent::Done { error, .. } = receive.recv_timeout(Duration::from_secs(60)).unwrap()
    else {
        panic!("expected the end of the build");
    };
    assert_eq!(error.unwrap().code, ErrorCode::IndexFailed);
    let q = query("ASV", SearchMode::Words, "light", Scope::All);
    let e = core.search.search(&core.library, &q, 0, 10).unwrap_err();
    assert_eq!(e.code, ErrorCode::IndexFailed);
    // Asking again neither builds again nor says anything else.
    let e = core.search.search(&core.library, &q, 0, 10).unwrap_err();
    assert_eq!(e.code, ErrorCode::IndexFailed);
    assert!(receive.recv_timeout(Duration::from_millis(500)).is_err());
    fs::remove_file(blocker).unwrap();
    core.search.ensure_index("ASV", true).unwrap();
    ready(&core, "ASV");
}

/// A query over several Bibles.
fn several(modules: &[&str], mode: SearchMode, text: &str, scope: Scope) -> SearchQuery {
    SearchQuery {
        modules: modules.iter().map(|m| (*m).to_owned()).collect(),
        ..query("", mode, text, scope)
    }
}

fn run(core: &StepCore, q: &SearchQuery) -> SearchResults {
    core.search.search(&core.library, q, 0, u32::MAX).unwrap()
}

fn modules_of(hit: &step_core::Hit) -> Vec<&str> {
    hit.texts.iter().map(|t| t.module.as_str()).collect()
}

/// The fixtures hold a KJV-numbered Bible (ASV) and a Hebrew-numbered one (OSHB): Malachi 4:2
/// of the one is Malachi 3:20 of the other.
#[test]
fn several_bibles_give_one_row_a_verse() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    for module in BIBLES {
        ready(&core, module);
    }
    let words = SearchMode::Words;
    let asv = search(&core, "ASV", words, "God");
    // A number both have: Elohim in the Hebrew, and in the ASV's tagging.
    let q = several(&["ASV", "OSHB"], SearchMode::Strongs, "H430", Scope::All);
    let both = run(&core, &q);
    let one = |m| search(&core, m, SearchMode::Strongs, "H430").total;
    assert!(both.total < one("ASV") + one("OSHB"), "verses are joined");
    assert!(both.total >= one("ASV").max(one("OSHB")));
    assert!(both.hits.iter().any(|h| modules_of(h) == ["ASV", "OSHB"]));
    let keys = places(&both);
    assert_eq!(keys.iter().collect::<BTreeSet<_>>().len(), keys.len());
    assert!(both.skipped.is_empty() && both.building.is_empty());
    // Pages are of rows.
    let page = core.search.search(&core.library, &q, 25, 25).unwrap();
    assert_eq!(page.total, both.total);
    assert_eq!(
        places(&page),
        keys.iter().skip(25).take(25).cloned().collect::<Vec<_>>()
    );

    // Each text keeps its own Bible's reference. The sun of righteousness is Malachi 4:2 in the
    // one and 3:20 in the other.
    let malachi = Scope::Range { text: "Mal".into() };
    let sun = run(
        &core,
        &several(&["ASV", "OSHB"], words, "sun OR שמש", malachi),
    );
    let sun = sun
        .hits
        .iter()
        .find(|h| name(&h.key) == "Mal.4.2")
        .expect("the sun of righteousness");
    let own: Vec<String> = sun.texts.iter().map(|t| name(&t.place)).collect();
    assert_eq!(own, ["Mal.4.2", "Mal.3.20"]);

    // A verse matches when one Bible's text has all the words: none are put together.
    let split = run(
        &core,
        &several(&["ASV", "OSHB"], words, "God אלהים", Scope::All),
    );
    assert_eq!(split.total, 0);
    // The order of the choosing does not change the rows, and a Bible chosen twice counts once.
    let twice = run(&core, &several(&["ASV", "ASV"], words, "God", Scope::All));
    assert_eq!((twice.total, places(&twice)), (asv.total, places(&asv)));
}

#[test]
fn a_bible_that_cannot_answer_is_named_and_the_others_do() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    ready(&core, "ASV");
    // OSHB has no New Testament: skipped, not an error.
    ready(&core, "OSHB");
    let nt = run(
        &core,
        &several(
            &["ASV", "OSHB"],
            SearchMode::Words,
            "God",
            Scope::NewTestament,
        ),
    );
    assert!(nt.total > 0 && nt.scope_note.is_none());
    assert_eq!(nt.skipped.len(), 1);
    assert_eq!(nt.skipped[0].module, "OSHB");
    let john = Scope::Range {
        text: "John".into(),
    };
    let typed = run(
        &core,
        &several(&["ASV", "OSHB"], SearchMode::Words, "God", john),
    );
    assert!(typed.total > 0 && typed.skipped[0].module == "OSHB");
    // No chosen Bible can read the range: the error is told.
    let none = Scope::Range {
        text: "nowhere".into(),
    };
    let q = several(&["ASV", "OSHB"], SearchMode::Words, "God", none);
    let e = core.search.search(&core.library, &q, 0, 25).unwrap_err();
    assert_eq!(e.code, ErrorCode::InvalidScope);
    // A Bible still being indexed is named, and the others' verses are shown.
    let soon = run(
        &core,
        &several(&["ASV", "Tisch"], SearchMode::Words, "God", Scope::All),
    );
    assert_eq!(soon.state, SearchState::Ready);
    assert!(soon.total > 0);
    let named: Vec<&str> = soon.building.iter().map(|b| b.module.as_str()).collect();
    assert_eq!(named, ["Tisch"]);
}

/// Whether there is Strong's data is a matter of the chosen Bibles, not of those that had a part
/// to search.
#[test]
fn a_testament_a_bible_lacks_does_not_say_it_has_no_numbers() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &["Tisch"]);
    ready(&core, "Tisch");
    let q = query("Tisch", SearchMode::Strongs, "G26", Scope::OldTestament);
    let none = run(&core, &q);
    assert!(none.scope_note.is_some(), "{none:?}");
    assert!(none.has_strongs_data);
}

fn subjects(core: &StepCore, modules: &[&str], text: &str, scope: &Scope) -> SubjectResults {
    let modules: Vec<String> = modules.iter().map(|m| (*m).to_owned()).collect();
    core.search
        .search_subjects(&core.library, &modules, text, scope)
        .unwrap()
}

#[test]
fn a_subject_gives_its_topics_subheadings_and_verses() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &BIBLES);
    for module in BIBLES {
        ready(&core, module);
    }
    let all = Scope::All;
    // A topic name lists its subheadings, as far as the Bible has their verses.
    let found = subjects(&core, &["ASV"], "malachi", &all);
    let topic = found
        .topics
        .iter()
        .find(|t| t.name == "MALACHI")
        .expect("Malachi");
    assert!(topic
        .entries
        .iter()
        .all(|e| e.verses > 0 || !e.see.is_empty()));
    // A word that is only in a subheading finds its topic, in any of its forms.
    let found = subjects(&core, &["ASV"], "adam creations", &all);
    let adam = found
        .topics
        .iter()
        .find(|t| t.name == "ADAM")
        .expect("Adam");
    assert!(adam
        .entries
        .iter()
        .any(|e| e.title.ends_with("Creation of")));
    let none = subjects(&core, &["ASV"], "zzzz", &all);
    assert!(none.topics.is_empty() && none.headings.is_empty());
    assert_eq!(
        subjects(&core, &["ASV"], " ", &all),
        SubjectResults::default()
    );

    // Its verses, with the text of each Bible that has them.
    let creation = subjects(&core, &["ASV", "OSHB"], "malachi", &all);
    let entry = &creation
        .topics
        .iter()
        .find(|t| t.name == "MALACHI")
        .expect("Malachi")
        .entries;
    let with_verses = entry.iter().find(|e| e.verses > 0).expect("a subheading");
    let modules = vec!["ASV".to_owned(), "OSHB".to_owned()];
    let verses = core
        .search
        .subject_verses(&core.library, &modules, with_verses.id, &all, 0, 1000)
        .unwrap();
    assert!(verses.total > 0);
    assert_eq!(verses.total as usize, verses.hits.len());
    for hit in &verses.hits {
        assert!(hit.texts.iter().all(|t| t.text.iter().all(|m| !m.marked)));
    }
    let unknown = core
        .search
        .subject_verses(&core.library, &modules, u32::MAX, &all, 0, 25)
        .unwrap_err();
    assert_eq!(unknown.code, ErrorCode::NoSuchEntry);
}

#[test]
fn a_new_testament_has_no_subheading_of_old_testament_verses_only() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &["Tisch", "FxEnglish"]);
    // Not waited for: the topics need no index.
    let has = |module, text| {
        !subjects(&core, &[module], text, &Scope::All)
            .topics
            .is_empty()
    };
    assert!(has("Tisch", "nathanael"));
    // Every verse about the making of Adam that the fixture has is in the Old Testament.
    assert!(has("FxEnglish", "adam creation") && !has("Tisch", "adam creation"));
    let lacking = subjects(&core, &["Tisch"], "adam", &Scope::OldTestament);
    assert!(lacking.topics.is_empty() && lacking.scope_note.is_some());
    let both = subjects(&core, &["Tisch", "FxEnglish"], "adam", &Scope::OldTestament);
    assert!(!both.topics.is_empty() && both.scope_note.is_none());
    assert_eq!(both.skipped[0].module, "Tisch");
}

#[test]
fn headings_of_the_chosen_bibles_are_found_with_their_verse() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &["FxEnglish", "ASV"]);
    let both = ["FxEnglish", "ASV"];
    // The topics are told while the headings are still to be indexed.
    let soon = subjects(&core, &both, "inheritance", &Scope::All);
    assert_ne!(soon.topics.len(), 0);
    for module in both {
        ready(&core, module);
    }
    let headed = |text: &str, scope: &Scope| -> Vec<(String, String)> {
        let found = subjects(&core, &both, text, scope);
        assert!(found.building.is_empty() && found.skipped.is_empty());
        found
            .headings
            .into_iter()
            .flat_map(|b| {
                assert_eq!(b.module, "FxEnglish", "the ASV fixture has none");
                b.headings
            })
            .map(|h| (name(&h.place), h.text))
            .collect()
    };
    let asher = [("Josh.19.24".to_owned(), "Asher’s Inheritance".to_owned())];
    assert_eq!(headed("asher inheritances", &Scope::All), asher);
    assert!(headed("inheritance", &Scope::All).len() > 1);
    assert_eq!(headed("inheritance", &Scope::NewTestament).len(), 0);
    // The lists of parallel passages under a heading are references, not headings.
    assert_eq!(headed("Ezekiel", &Scope::All).len(), 0);
    // A heading is no part of the verse for the other searches.
    let words = search(
        &core,
        "FxEnglish",
        SearchMode::Phrase,
        "Asher’s Inheritance",
    );
    assert_eq!(words.total, 0);
}

#[test]
fn a_topic_is_listed_once_however_nave_orders_its_subheadings() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &["FxEnglish"]);
    let found = subjects(&core, &["FxEnglish"], "christ", &Scope::All);
    let names: Vec<&str> = found.topics.iter().map(|t| t.name.as_str()).collect();
    assert!(names.contains(&"JESUS"));
    assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), names.len());
}

/// A French Bible of one verse with a heading, in the plain `RawText` layout.
fn french(modules: &Path) {
    let data = modules.join("modules/texts/rawtext/fr");
    fs::create_dir_all(&data).unwrap();
    fs::create_dir_all(modules.join("mods.d")).unwrap();
    fs::write(
        modules.join("mods.d/fr.conf"),
        "[Fr]\nDataPath=./modules/texts/rawtext/fr/\nModDrv=RawText\nSourceType=OSIS\n\
         Lang=fr\nEncoding=UTF-8\n",
    )
    .unwrap();
    let text = "<title>La lumière</title>Que la lumière soit.";
    // Six bytes an entry, where and how long: the module, testament, book and chapter headings
    // come before Genesis 1:1.
    let mut index = vec![0u8; 4 * 6];
    index.extend(0u32.to_le_bytes());
    index.extend(u16::try_from(text.len()).unwrap().to_le_bytes());
    fs::write(data.join("ot.vss"), index).unwrap();
    fs::write(data.join("ot"), text).unwrap();
}

#[test]
fn a_heading_is_found_without_its_accents_as_a_word_is() {
    let dir = tempfile::tempdir().unwrap();
    french(&dir.path().join("data/modules"));
    let core = open(dir.path(), &[]);
    ready(&core, "Fr");
    assert_eq!(search(&core, "Fr", SearchMode::Words, "lumiere").total, 1);
    for text in ["lumiere", "lumière", "lumières"] {
        let found = subjects(&core, &["Fr"], text, &Scope::All);
        let headings: Vec<&str> = found
            .headings
            .iter()
            .flat_map(|b| &b.headings)
            .map(|h| h.text.as_str())
            .collect();
        assert_eq!(headings, ["La lumière"], "{text}");
    }
}

#[test]
fn the_topic_that_is_named_comes_before_those_that_mention_it() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path(), &["ASV"]);
    let first = |text| {
        let found = subjects(&core, &["ASV"], text, &Scope::All);
        found.topics.first().map(|t| t.name.clone())
    };
    assert_eq!(first("god").as_deref(), Some("GOD"));
    // As a "see also" of a subheading is searched for.
    assert_eq!(first("GOD  Holiness of").as_deref(), Some("GOD"));
}
