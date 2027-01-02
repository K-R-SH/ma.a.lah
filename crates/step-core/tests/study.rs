#![allow(
    clippy::assertions_on_result_states,
    clippy::expect_used,
    clippy::items_after_statements,
    clippy::string_slice,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use jsword_rs::module::{discover, supported};
use jsword_rs::storage::FsStorage;
use jsword_rs::sword::Module;
use step_core::{ErrorCode, Library, Piece, Run, SettingsStore, StrongsLanguage, STEP_LEXICON};

/// Whether the tests read the complete modules. Their lexicons have entries the fixtures leave out,
/// so a few numbers that stay plain text with the fixtures are links there.
fn complete() -> bool {
    std::env::var_os("JSWORD_RS_MODULES").is_some()
}

fn has_link(p: &[Piece]) -> bool {
    p.iter().any(|p| matches!(p, Piece::Link { .. }))
}

struct Env {
    _tmp: tempfile::TempDir,
    lib: Library,
    root: PathBuf,
}

/// A library over the fixture modules, or over the complete modules when `JSWORD_RS_MODULES` is set.
fn env() -> Env {
    let root = match std::env::var_os("JSWORD_RS_MODULES") {
        Some(p) => PathBuf::from(p),
        None => common::fixtures(),
    };
    let tmp = tempfile::tempdir().unwrap();
    let settings = Arc::new(SettingsStore::open(&tmp.path().join("config")).unwrap());
    Env {
        lib: Library::new(root.clone(), None, settings),
        root,
        _tmp: tmp,
    }
}

/// A library holding only the named fixture modules.
fn env_with(ids: &[&str]) -> (tempfile::TempDir, Library) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data/modules");
    common::copy_modules(&root, ids);
    let settings = Arc::new(SettingsStore::open(&tmp.path().join("config")).unwrap());
    (tmp, Library::new(root, None, settings))
}

fn pieces_text(p: &[Piece]) -> String {
    p.iter()
        .map(|p| match p {
            Piece::Text { text } | Piece::Link { text, .. } => text.as_str(),
        })
        .collect()
}

#[test]
fn greek_entry_is_cut_into_its_parts() {
    let e = env();
    let entry = e.lib.get_lexicon_entry("G25", None).unwrap();
    assert_eq!(entry.number, "G25");
    assert_eq!(entry.module, "StrongsGreek");
    assert_eq!(entry.headword.as_deref(), Some("ἀγαπάω"));
    assert_eq!(entry.transliteration.as_deref(), Some("agapao"));
    assert_eq!(entry.pronunciation.as_deref(), Some("ag-ap-ah'-o"));
    assert!(pieces_text(&entry.etymology).starts_with("perhaps from agan"));
    assert_eq!(
        pieces_text(&entry.meaning),
        "to love (in a social or moral sense)"
    );
    assert_eq!(
        entry.renderings.as_deref(),
        Some("(be-)love(-ed). Compare 5368.")
    );
    // the see-lines point at entries the fixture lexicon does not have, so there they stay text
    assert_eq!(
        pieces_text(&entry.see),
        " see GREEK for 5689 see GREEK for 5368"
    );
    assert_eq!(has_link(&entry.see), complete());
}

#[test]
fn numbers_with_an_entry_are_links() {
    let e = env();
    // 26 comes from 25, which the fixture has
    let entry = e.lib.get_lexicon_entry("G26", None).unwrap();
    assert_eq!(
        entry.etymology,
        vec![
            Piece::Text {
                text: "from ".into()
            },
            Piece::Link {
                text: "25".into(),
                number: "G25".into()
            }
        ]
    );
    assert!(entry
        .see
        .iter()
        .any(|p| matches!(p, Piece::Link { number, .. } if number == "G25")));
}

#[test]
fn every_form_of_a_number_reads_the_same_entry() {
    let e = env();
    let a = e.lib.get_lexicon_entry("G26", None).unwrap();
    for s in ["g0026", "G00026", "strong:G26", " G26 "] {
        assert_eq!(e.lib.get_lexicon_entry(s, None).unwrap(), a, "{s}");
    }
    let h = e.lib.get_lexicon_entry("H776", None).unwrap();
    assert_eq!(e.lib.get_lexicon_entry("H0776", None).unwrap(), h);
    // a letter is kept out of the lookup, and the entry says which it was
    let mut lettered = e.lib.get_lexicon_entry("H776a", None).unwrap();
    assert_eq!(lettered.number, "H776A");
    lettered.number.clone_from(&h.number);
    assert_eq!(lettered, h);
}

#[test]
fn hebrew_entry_gets_its_headword_from_open_scriptures() {
    let e = env();
    let h = e.lib.get_lexicon_entry("H776", None).unwrap();
    assert_eq!(h.module, "StrongsHebrew");
    assert_eq!(h.headword.as_deref(), Some("אֶרֶץ"));
    assert!(h
        .headword_source
        .as_deref()
        .unwrap()
        .starts_with("Open Scriptures"));
    assert_eq!(h.transliteration.as_deref(), Some("'erets"));
    assert_eq!(h.pronunciation.as_deref(), Some("eh'-rets"));
    assert!(h.etymology.is_empty(), "the first clause names no number");
    assert!(pieces_text(&h.meaning).starts_with("from an unused root probably"));
    assert!(h
        .renderings
        .as_deref()
        .unwrap()
        .starts_with("X common, country"));
    // a Hebrew entry links to a Hebrew entry
    let t = e.lib.get_lexicon_entry("H3068", None).unwrap();
    assert_eq!(has_link(&t.etymology), complete());
    let t = e.lib.get_lexicon_entry("H430", None).unwrap();
    assert_ne!(t.see, Vec::<step_core::Piece>::new());
}

#[test]
fn a_greek_entry_that_comes_from_hebrew_links_to_hebrew() {
    // Entry 2 is "of Hebrew origin (175)"; the Hebrew lexicon of the fixtures lacks 175
    let e = env();
    let a = e.lib.get_lexicon_entry("G2", None).unwrap();
    assert_eq!(pieces_text(&a.etymology), "of Hebrew origin (175)");
    assert_eq!(has_link(&a.etymology), complete());
}

#[test]
fn errors_say_what_is_missing() {
    let e = env();
    let err = e.lib.get_lexicon_entry("G9999", None).unwrap_err();
    assert_eq!(err.code, ErrorCode::NoSuchEntry);
    for junk in ["", "twenty", "G0", "X5"] {
        assert_eq!(
            e.lib.get_lexicon_entry(junk, None).unwrap_err().code,
            ErrorCode::NoSuchEntry,
            "{junk}"
        );
    }
    // only a Greek lexicon installed: a Hebrew number has no lexicon
    let (_t, lib) = env_with(&["StrongsGreek", "ASV"]);
    let err = lib.get_lexicon_entry("H776", None).unwrap_err();
    assert_eq!(err.code, ErrorCode::NoLexicon);
    assert!(err.message.contains("Hebrew"), "{}", err.message);
    assert!(lib.get_lexicon_entry("G25", None).is_ok());
    // none at all
    let (_t, lib) = env_with(&["ASV"]);
    assert_eq!(
        lib.get_lexicon_entry("G25", None).unwrap_err().code,
        ErrorCode::NoLexicon
    );
}

/// A lexicon that is read first and lacks a number leaves it to Strong's.
#[test]
fn a_number_the_first_lexicon_lacks_is_read_from_strongs() {
    let (tmp, lib) = env_with(&["StrongsGreek", "SynDict"]);
    let conf = tmp.path().join("data/modules/mods.d/syndict.conf");
    let mut text = std::fs::read_to_string(&conf).unwrap();
    text.push_str("\nFeature=GreekDef\n");
    std::fs::write(&conf, text).unwrap();
    let entry = lib.get_lexicon_entry("G25", None).unwrap();
    assert_eq!(entry.module, "StrongsGreek");
}

#[test]
fn a_greek_number_never_reads_the_hebrew_lexicon() {
    let (_t, lib) = env_with(&["StrongsHebrew"]);
    assert_eq!(
        lib.get_lexicon_entry("G25", None).unwrap_err().code,
        ErrorCode::NoLexicon
    );
    assert!(lib.get_lexicon_entry("H776", None).is_ok());
}

#[test]
fn a_lexicon_is_not_a_bible_for_reading() {
    let e = env();
    let err = e.lib.chapter("StrongsGreek", "John", 1).unwrap_err();
    assert_eq!(err.code, ErrorCode::Module);
}

/// The text of an entry with its markup taken away: tags removed, the old Latin-letter spelling
/// (`orth type="writing"`) left out because the panel does not show it, the braces round the
/// pronunciation removed.
fn bare_source(raw: &str, tei: bool) -> String {
    if !tei {
        // plain text has no markup: a `<` is a letter of the text
        return bare(raw).replace(['{', '}'], "");
    }
    let mut s = raw.to_owned();
    while let Some(at) = s.find("<orth type=\"writing\">") {
        let end = s[at..].find("</orth>").expect("closed orth") + at + "</orth>".len();
        s.replace_range(at..end, "");
    }
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if in_tag => {}
            _ => out.push(c),
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace(['{', '}'], "")
        .split_whitespace()
        .collect()
}

fn bare(s: &str) -> String {
    s.split_whitespace().collect()
}

#[test]
fn every_entry_put_back_together_is_the_source_text() {
    let e = env();
    let storage: Arc<dyn jsword_rs::storage::Storage> = Arc::new(FsStorage::new(&e.root));
    let infos = supported(discover(storage.as_ref()).unwrap());
    let mut checked = 0;
    for id in ["StrongsGreek", "StrongsHebrew"] {
        let info = infos.iter().find(|i| i.id() == id).unwrap();
        let module = Module::open(storage.clone(), info).unwrap();
        let letter = if id == "StrongsGreek" { 'G' } else { 'H' };
        let mut with_etymology = 0;
        let mut with_renderings = 0;
        let mut with_links = 0;
        for key in module.keys().unwrap() {
            let Ok(n) = key.parse::<u32>() else { continue };
            if n == 0 {
                continue;
            }
            let raw = module.read_entry(&key).unwrap();
            let entry = match e.lib.get_lexicon_entry(&format!("{letter}{n}"), None) {
                Ok(entry) => entry,
                // tense numbers hold only a placeholder, and are reported as having no entry
                Err(err) if err.code == ErrorCode::NoSuchEntry && raw.contains("@@@@") => continue,
                Err(err) => panic!("{id} {key}: {err}"),
            };
            // the Hebrew header repeats the number in front of the transliteration
            // (as the source writes it: entry 8483 begins "8383" in the complete module)
            let lead: String = if letter == 'H' {
                raw.trim_start()
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect()
            } else {
                String::new()
            };
            let parts = [
                // a headword from elsewhere is not part of the lexicon's text
                entry
                    .headword
                    .clone()
                    .filter(|_| entry.headword_source.is_none())
                    .unwrap_or_default(),
                entry
                    .transliteration
                    .clone()
                    // one that came with a borrowed headword is not the lexicon's either
                    .filter(|t| entry.headword_source.is_none() || raw.contains(t.as_str()))
                    .unwrap_or_default(),
                entry.pronunciation.clone().unwrap_or_default(),
            ];
            let split_text = [
                pieces_text(&entry.etymology),
                if entry.etymology.is_empty() {
                    String::new()
                } else {
                    ";".into()
                },
                pieces_text(&entry.meaning),
                entry
                    .renderings
                    .as_ref()
                    .map(|r| format!(":--{r}"))
                    .unwrap_or_default(),
                pieces_text(&entry.see),
            ]
            .concat();
            let whole = format!("{lead}{}{split_text}", parts.concat());
            // The Chinese notes in some Greek pronunciations are put into English, so for those
            // entries only the text after the pronunciation can be compared.
            if raw.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)) {
                assert!(
                    !whole
                        .chars()
                        .any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)),
                    "{id} {key}"
                );
                assert!(
                    bare_source(&raw, true).ends_with(&bare(&split_text).replace(['{', '}'], "")),
                    "{id} {key}"
                );
                checked += 1;
                continue;
            }
            // braces are taken out of the source text, so they are out of this side too
            assert_eq!(
                bare(&whole).replace(['{', '}'], ""),
                bare_source(&raw, letter == 'G'),
                "{id} {key}"
            );
            // nothing in a piece is a line wrap or a double space
            for p in entry.etymology.iter().chain(&entry.meaning) {
                let t = match p {
                    Piece::Text { text } | Piece::Link { text, .. } => text,
                };
                assert!(!t.contains('\n') && !t.contains("  "), "{id} {key}: {t:?}");
            }
            with_etymology += usize::from(!entry.etymology.is_empty());
            with_renderings += usize::from(entry.renderings.is_some());
            with_links += entry
                .etymology
                .iter()
                .chain(&entry.see)
                .filter(|p| matches!(p, Piece::Link { .. }))
                .count();
            checked += 1;
        }
        assert!(with_etymology > 0 && with_renderings > 0, "{id}");
        eprintln!("{id}: {with_etymology} with etymology, {with_renderings} with renderings, {with_links} links");
        let _ = with_links;
    }
    assert!(checked >= 20, "checked {checked}");
}

fn codes(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn greek_codes_expand_with_or_without_a_prefix() {
    let e = env();
    let out = e
        .lib
        .expand_morphology(&codes(&["robinson:V-IAI-3S", "sb:V-IAI-3S", "V-IAI-3S"]));
    assert_eq!(out.len(), 3);
    for (o, code) in out
        .iter()
        .zip(["robinson:V-IAI-3S", "sb:V-IAI-3S", "V-IAI-3S"])
    {
        let step_core::Morphology::Expanded {
            code: c,
            scheme,
            source,
            parts,
        } = o
        else {
            panic!("{o:?}")
        };
        assert_eq!(
            (c.as_str(), scheme.as_str(), source.as_str()),
            (code, "robinson", "table")
        );
        assert_eq!(parts.len(), 1);
        let rows: Vec<&str> = parts[0].rows.iter().map(|r| r.value.as_str()).collect();
        assert_eq!(
            rows,
            [
                "Verb",
                "Imperfect",
                "Active",
                "Indicative",
                "3rd",
                "Singular"
            ]
        );
        assert_ne!(parts[0].sentence, Vec::<step_core::MorphRun>::new());
    }
}

#[test]
fn hebrew_codes_expand_part_by_part() {
    let e = env();
    // codes of the OSHB module: a word with a prefix and a suffix, and one with a part the table lacks
    let out = e
        .lib
        .expand_morphology(&codes(&["oshm:HC/Ncmpc/Sp3ms", "oshm:HTa/Ncmsa"]));
    // the second code has a part only Open Scriptures describes
    let step_core::Morphology::Expanded {
        scheme,
        source,
        parts,
        ..
    } = &out[0]
    else {
        panic!("{:?}", out[0])
    };
    assert_eq!((scheme.as_str(), source.as_str()), ("oshm", "table"));
    let labels: Vec<_> = parts.iter().map(|p| p.label.as_deref()).collect();
    assert_eq!(labels, [Some("Prefix"), Some("Word"), Some("Suffix")]);
    assert!(parts
        .iter()
        .all(|p| !p.rows.is_empty() && p.unknown.is_none()));
    let step_core::Morphology::Expanded { source, parts, .. } = &out[1] else {
        panic!("{:?}", out[1])
    };
    assert_eq!(source, "table+oshm");
    assert_eq!(parts[0].rows[0].value, "Particle");
    assert_ne!(parts[1].rows, Vec::<step_core::MorphRow>::new());
}

#[test]
fn codes_that_cannot_be_expanded_come_back_as_they_are() {
    let e = env();
    let list = [
        "robinson:ZZZ-NOPE",
        "strongsMorph:G5719",
        "oshm:HTz",
        "junk",
        "",
    ];
    let out = e.lib.expand_morphology(&codes(&list));
    assert_eq!(out.len(), list.len());
    for (o, want) in out.iter().zip(list) {
        let step_core::Morphology::Unknown { code, reason } = o else {
            panic!("{want}: {o:?}")
        };
        assert_eq!(code, want);
        assert_ne!(reason, "");
    }
    assert_eq!(
        e.lib.expand_morphology(&[]),
        Vec::<step_core::Morphology>::new()
    );
}

#[test]
fn a_verb_number_of_the_kjv_is_put_in_words() {
    let e = env();
    let out = e
        .lib
        .expand_morphology(&codes(&["strongMorph:TH8804", "strongMorph:TH1"]));
    let step_core::Morphology::Expanded { source, parts, .. } = &out[0] else {
        panic!("{out:?}")
    };
    assert_eq!(source, "openscriptures");
    assert_eq!(parts[0].summary.as_deref(), Some("Verb Qal Perfect"));
    assert!(matches!(out[1], step_core::Morphology::Unknown { .. }));
}

/// The codes that STEP's table does not list are read from an installed Robinson module if there
/// is one (the complete modules have it, the fixtures do not).
#[test]
fn codes_missing_from_the_table_use_an_installed_robinson_module() {
    let e = env();
    let out = e.lib.expand_morphology(&codes(&["robinson:P-GS"]));
    let robinson_installed = std::env::var_os("JSWORD_RS_MODULES").is_some();
    match &out[0] {
        step_core::Morphology::Expanded { source, parts, .. } if robinson_installed => {
            assert_eq!(source, "Robinson");
            assert_eq!(parts[0].rows[0].value, "Personal pronoun");
        }
        step_core::Morphology::Unknown { .. } if !robinson_installed => {}
        other => panic!("{other:?}"),
    }
}

/// How much of a tagged Bible the table explains (plan task 1.1).
#[test]
fn the_table_explains_nearly_every_code_of_the_greek_bibles() {
    let e = env();
    let storage: Arc<dyn jsword_rs::storage::Storage> = Arc::new(FsStorage::new(&e.root));
    let infos = supported(discover(storage.as_ref()).unwrap());
    let info = infos.iter().find(|i| i.id() == "Tisch").unwrap();
    let module = Module::open(storage.clone(), info).unwrap();
    let (mut total, mut known) = (0u32, 0u32);
    let mut seen = std::collections::HashMap::new();
    fn walk(n: &jsword_rs::osis::Node, out: &mut Vec<String>) {
        if let jsword_rs::osis::Node::Word(w) = n {
            out.extend(w.morph.iter().cloned());
        }
        n.children().iter().for_each(|c| walk(c, out));
    }
    for o in module.entry_ordinals().unwrap() {
        let raw = module.read_ordinal(o).unwrap();
        let mut found = Vec::new();
        for n in &jsword_rs::osis::parse(&raw).nodes {
            walk(n, &mut found);
        }
        for c in found {
            *seen.entry(c).or_insert(0u32) += 1;
        }
    }
    let list: Vec<String> = seen.keys().cloned().collect();
    for (code, out) in list.iter().zip(e.lib.expand_morphology(&list)) {
        let n = seen[code];
        total += n;
        if matches!(out, step_core::Morphology::Expanded { .. }) {
            known += n;
        }
    }
    assert!(total > 1000, "{total}");
    let share = f64::from(known) / f64::from(total);
    eprintln!(
        "Tisch: {known} of {total} code occurrences expand ({:.2}%)",
        share * 100.0
    );
    assert!(share >= 0.995, "{share}");
}

/// Plan target: a lookup, with the entry document built, takes under 50 ms. The limit here is wider
/// so a slow CI machine does not fail it; the figure on the complete modules is in the pull request.
#[test]
fn a_lookup_is_fast() {
    let e = env();
    e.lib.get_lexicon_entry("G26", None).unwrap();
    let start = std::time::Instant::now();
    let rounds = 40;
    for i in 0..rounds {
        let number = if i % 2 == 0 { "G26" } else { "H776" };
        e.lib.get_lexicon_entry(number, None).unwrap();
    }
    let each = start.elapsed() / rounds;
    eprintln!("a lookup takes {each:?}");
    let limit = if std::env::var_os("CI").is_some() {
        250
    } else {
        50
    };
    assert!(each.as_millis() < limit, "{each:?}");
}

#[test]
fn step_gives_a_gloss_and_a_definition_with_verse_links() {
    let e = env();
    let entry = e.lib.get_lexicon_entry("G26", Some(STEP_LEXICON)).unwrap();
    assert_eq!(entry.module, "step");
    // STEP writes the accent as U+1F71, which is kept as it is
    assert_eq!(
        entry.headword.as_deref(),
        Some("\u{1f00}\u{3b3}\u{1f71}\u{3c0}\u{3b7}")
    );
    assert_eq!(entry.transliteration.as_deref(), Some("agapē"));
    assert_eq!(entry.senses.len(), 1);
    assert_eq!(entry.senses[0].gloss, "love");
    assert_eq!(entry.senses[0].number, "G26");
    assert!(entry.senses[0].meaning.iter().any(|r| matches!(
        r,
        Run::Ref { target, .. } if target == "John.13.35"
    )));
    assert!(entry.meaning.is_empty() && entry.meaning_source.is_none());
}

#[test]
fn step_lists_every_person_who_shares_a_number() {
    let e = env();
    let entry = e
        .lib
        .get_lexicon_entry("G2424", Some(STEP_LEXICON))
        .unwrap();
    let numbers: Vec<_> = entry.senses.iter().map(|s| s.number.as_str()).collect();
    assert_eq!(numbers, ["G2424G", "G2424H", "G2424I", "G2424J", "G2424K"]);
    assert_eq!(entry.senses[0].gloss, "Jesus");
    assert_eq!(entry.senses[2].gloss, "Joshua");
}

#[test]
fn a_hebrew_step_entry_takes_its_meaning_from_strongs() {
    let e = env();
    let entry = e.lib.get_lexicon_entry("H430", Some(STEP_LEXICON)).unwrap();
    assert_eq!(entry.senses[0].gloss, "God");
    assert!(entry.senses.iter().all(|s| s.meaning.is_empty()));
    assert_ne!(entry.meaning, Vec::<step_core::Piece>::new());
    assert!(entry.meaning_source.is_some());

    // with no Hebrew lexicon installed the entry is still shown, without a meaning
    let (_t, lib) = env_with(&["ASV"]);
    let entry = lib.get_lexicon_entry("H2896", Some(STEP_LEXICON)).unwrap();
    assert_eq!(entry.senses[0].gloss, "pleasant");
    assert!(entry.meaning.is_empty() && entry.meaning_source.is_none());
}

#[test]
fn a_chosen_lexicon_is_read_alone_and_a_removed_one_is_step() {
    let e = env();
    let entry = e
        .lib
        .get_lexicon_entry("G25", Some("StrongsGreek"))
        .unwrap();
    assert_eq!(entry.module, "StrongsGreek");
    assert_eq!(entry.senses, Vec::<step_core::Sense>::new());
    let gone = e
        .lib
        .get_lexicon_entry("G25", Some("NotInstalled"))
        .unwrap();
    assert_eq!(gone.module, "step");
    assert_eq!(
        e.lib
            .get_lexicon_entry("G99999", Some(STEP_LEXICON))
            .unwrap_err()
            .code,
        ErrorCode::NoSuchEntry
    );
}

#[test]
fn step_is_listed_first_among_the_lexicons_of_a_language() {
    let e = env();
    let ids: Vec<_> = e
        .lib
        .list_lexicons(StrongsLanguage::Greek)
        .unwrap()
        .into_iter()
        .map(|l| l.id)
        .collect();
    assert_eq!(ids[0], "step");
    assert!(ids.contains(&"StrongsGreek".to_owned()), "{ids:?}");
    assert!(!ids.contains(&"StrongsHebrew".to_owned()), "{ids:?}");
}

/// A lexicon that files its entries under the word, with the number pointing there, as
/// Abbott-Smith does.
#[test]
fn a_linked_entry_is_read_from_the_word_and_shown_whole() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data/modules");
    let dir = root.join("modules/lexdict/rawld/linked");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(root.join("mods.d")).unwrap();
    std::fs::write(
        root.join("mods.d/linked.conf"),
        "[Linked]\nDescription=Linked\nModDrv=RawLD\nEncoding=UTF-8\nFeature=GreekDef\n\
         DataPath=./modules/lexdict/rawld/linked/d\n",
    )
    .unwrap();
    let (mut idx, mut dat) = (Vec::new(), Vec::new());
    for (key, text) in [
        ("AGAPE", "love; see Jn 13:35, 25 times"),
        // the empty line keeps the reader of the module from following the link itself
        ("G0025", "\n@LINK AGAPE"),
    ] {
        let record = format!("{key}\n{text}\n");
        idx.extend_from_slice(&u32::try_from(dat.len()).unwrap().to_le_bytes());
        idx.extend_from_slice(&u16::try_from(record.len()).unwrap().to_le_bytes());
        dat.extend_from_slice(record.as_bytes());
    }
    std::fs::write(dir.join("d.idx"), idx).unwrap();
    std::fs::write(dir.join("d.dat"), dat).unwrap();
    let settings = Arc::new(SettingsStore::open(&tmp.path().join("config")).unwrap());
    let lib = Library::new(root, None, settings);

    let entry = lib.get_lexicon_entry("G25", Some("Linked")).unwrap();
    assert!(entry.etymology.is_empty() && !has_link(&entry.meaning));
    assert_eq!(pieces_text(&entry.meaning), "love; see Jn 13:35, 25 times");
}

/// Every verse STEP's definitions link to is one the KJV has, and no two senses of a number share
/// theirs.
#[test]
fn step_definitions_link_only_to_real_verses_and_number_their_senses_apart() {
    let e = env();
    let kjv = jsword_rs::versification::Versification::kjv();
    for number in ["G5613", "H2148", "G846", "G2316", "G25"] {
        let entry = e.lib.get_lexicon_entry(number, Some(STEP_LEXICON)).unwrap();
        let mut seen = std::collections::HashSet::new();
        for sense in &entry.senses {
            assert!(seen.insert(&sense.number), "{} twice", sense.number);
            for run in &sense.meaning {
                if let step_core::Run::Ref { target, .. } = run {
                    let mut parts = target.split('.');
                    let book = parts.next().unwrap();
                    let chapter = parts.next().unwrap().parse().unwrap();
                    let verse = parts.next().unwrap().parse().unwrap();
                    jsword_rs::reference::VerseKey::new(kjv, book, chapter, verse).unwrap();
                }
            }
        }
    }
}

/// A module to make: its id, whether it is TEI, and its entries.
type Made<'a> = (&'a str, bool, &'a [(&'a str, &'a str)]);

/// A library of small lexicon modules made for one test.
fn lexicons(made: &[Made<'_>]) -> (tempfile::TempDir, Library) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data/modules");
    std::fs::create_dir_all(root.join("mods.d")).unwrap();
    for (id, tei, entries) in made {
        let lower = id.to_lowercase();
        let dir = root.join("modules/lexdict/rawld").join(&lower);
        std::fs::create_dir_all(&dir).unwrap();
        let source = if *tei { "SourceType=TEI\n" } else { "" };
        std::fs::write(
            root.join("mods.d").join(format!("{lower}.conf")),
            format!(
                "[{id}]\nDescription={id}\nModDrv=RawLD\nEncoding=UTF-8\nFeature=GreekDef\n{source}\
                 DataPath=./modules/lexdict/rawld/{lower}/d\n"
            ),
        )
        .unwrap();
        let (mut idx, mut dat) = (Vec::new(), Vec::new());
        // an earlier key, as in a whole lexicon: the reader takes the keys' form from the file
        for (key, text) in [("G0001", "alpha")].iter().chain(*entries) {
            let record = format!("{key}\n{text}\n");
            idx.extend_from_slice(&u32::try_from(dat.len()).unwrap().to_le_bytes());
            idx.extend_from_slice(&u16::try_from(record.len()).unwrap().to_le_bytes());
            dat.extend_from_slice(record.as_bytes());
        }
        std::fs::write(dir.join("d.idx"), idx).unwrap();
        std::fs::write(dir.join("d.dat"), dat).unwrap();
    }
    let settings = Arc::new(SettingsStore::open(&tmp.path().join("config")).unwrap());
    let lib = Library::new(root, None, settings);
    (tmp, lib)
}

/// Dodson gives the word, its grammar and the definition: all of them are shown.
#[test]
fn a_dodson_entry_is_shown_whole() {
    let entry = "<entryFree n=\"G0022\"><foreign xml:lang=\"grc\">ἄγαμος, οῦ</foreign><lb/>n.f.\
                 <lb/><def>unmarried</def></entryFree>";
    let (_t, lib) = lexicons(&[("Dodson", true, &[("G0022", entry)])]);
    let entry = lib.get_lexicon_entry("G22", Some("Dodson")).unwrap();
    assert_eq!(entry.headword.as_deref(), Some("ἄγαμος, οῦ"));
    let [step_core::Piece::Text { text }] = entry.meaning.as_slice() else {
        panic!("{:?}", entry.meaning);
    };
    assert_eq!(text, "n.f. unmarried");
}

/// Strong's picked: a number only another lexicon has is not a link, as it would open nothing.
#[test]
fn a_chosen_lexicon_links_only_to_its_own_entries() {
    let (_t, lib) = lexicons(&[
        (
            "StrongsGreek",
            false,
            &[("G0025", "compare 26; love")] as &[_],
        ),
        ("Other", false, &[("G0026", "love")]),
    ]);
    let entry = lib.get_lexicon_entry("G25", Some("StrongsGreek")).unwrap();
    assert!(
        !format!("{:?}", entry.etymology).contains("Link"),
        "{entry:?}"
    );
    // with none picked, the other lexicon is asked for what Strong's lacks, so the link stands
    let entry = lib.get_lexicon_entry("G25", None).unwrap();
    assert!(
        format!("{:?}", entry.etymology).contains("Link"),
        "{entry:?}"
    );
    let entry = lib.get_lexicon_entry("G26", Some("Other")).unwrap();
    // a lexicon that is not Strong's and gives no headword gets STEP's
    assert!(entry.headword.is_some() && entry.headword_source.is_some());
}

#[test]
fn a_lettered_number_keeps_its_letter_and_is_headed_by_its_sense() {
    let e = env();
    let joshua = e.lib.get_lexicon_entry("G2424I", Some("step")).unwrap();
    assert_eq!(joshua.number, "G2424I");
    assert!(joshua.senses.iter().any(|s| s.number == joshua.number));
    // Urim (`H217B`) is another word than the first sense, "light"
    let urim = e.lib.get_lexicon_entry("H217B", Some("step")).unwrap();
    let sense = urim.senses.iter().find(|s| s.number == "H217B").unwrap();
    assert_eq!(urim.headword.as_deref(), Some(sense.headword.as_str()));
    assert_ne!(sense.headword, urim.senses[0].headword);
}

#[test]
fn a_lettered_number_reads_the_entry_of_a_lexicon_module() {
    let e = env();
    let plain = e.lib.get_lexicon_entry("G25", None).unwrap();
    let lettered = e.lib.get_lexicon_entry("G25G", None).unwrap();
    assert_eq!(lettered.number, "G25G");
    assert_eq!(lettered.meaning, plain.meaning);
    assert_eq!(lettered.related, plain.related);
}
