mod common;

use std::collections::HashMap;
use std::io::{Cursor, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use flate2::write::GzEncoder;
use step_core::repository::Response;
use step_core::{
    CatalogState, Dirs, Error, ErrorCode, Fetch, ModuleKind, Repositories, Result, StepCore,
};

/// Answers from memory and records what was asked for.
#[derive(Default)]
struct FakeFetch {
    files: Mutex<HashMap<String, Vec<u8>>>,
    asked: Mutex<Vec<String>>,
    /// Run once while the next request is under way.
    during: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl FakeFetch {
    fn serve(&self, url: &str, bytes: Vec<u8>) {
        self.files.lock().unwrap().insert(url.to_owned(), bytes);
    }

    fn offline(&self) {
        self.files.lock().unwrap().clear();
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

impl Fetch for FakeFetch {
    fn get(&self, url: &str) -> Result<Response> {
        self.asked.lock().unwrap().push(url.to_owned());
        if let Some(run) = self.during.lock().unwrap().take() {
            run();
        }
        match self.files.lock().unwrap().get(url) {
            Some(b) => Ok(Response {
                length: Some(b.len() as u64),
                body: Box::new(Cursor::new(b.clone())),
            }),
            None => Err(Error::new(ErrorCode::RepositoryUnreachable, "offline")),
        }
    }
}

const CROSSWIRE: &str = "https://crosswire.org/ftpmirror/pub/sword/raw/mods.d.tar.gz";

fn tar_gz(files: &[(&str, &str)]) -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());
    for (name, text) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(text.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        tar.append_data(&mut header, name, text.as_bytes()).unwrap();
    }
    let mut gz = GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&tar.into_inner().unwrap()).unwrap();
    gz.finish().unwrap()
}

fn conf(id: &str, extra: &str) -> String {
    format!(
        "[{id}]\nDataPath=./modules/texts/ztext/x/\nModDrv=zText\nSourceType=OSIS\n\
         CompressType=ZIP\nLang=en\nDescription=The {id} text\n{extra}"
    )
}

/// An invented list: one of each state, and two modules that are not listed.
fn list() -> Vec<u8> {
    let confs = [
        (
            "new",
            conf(
                "New",
                "Version=2.0\nInstallSize=1234\nDistributionLicense=Public Domain\n",
            ),
        ),
        ("asv", conf("ASV", "Version=99.0\n")),
        ("tisch", conf("Tisch", "Version=0.1\n")),
        ("locked", conf("Locked", "CipherKey=\n")),
        (
            "gbf",
            conf("Old", "").replace("SourceType=OSIS", "SourceType=GBF"),
        ),
        (
            "xz",
            conf("Packed", "").replace("CompressType=ZIP", "CompressType=XZ"),
        ),
        (
            "comm",
            conf("Comm", "").replace("ModDrv=zText", "ModDrv=zCom"),
        ),
        ("bad", conf("../Bad", "")),
    ];
    let files: Vec<(String, String)> = confs
        .into_iter()
        .map(|(n, c)| (format!("mods.d/{n}.conf"), c))
        .collect();
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(n, c)| (n.as_str(), c.as_str()))
        .collect();
    tar_gz(&files)
}

struct Setup {
    core: StepCore,
    repositories: Repositories,
    fetch: Arc<FakeFetch>,
    dir: tempfile::TempDir,
}

fn setup() -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let config = dir.path().join("config");
    common::copy_modules(&data.join("modules"), &["ASV", "Tisch"]);
    let core = StepCore::open(Dirs {
        data: data.clone(),
        config: config.clone(),
        bundled: None,
    })
    .unwrap();
    let fetch = Arc::new(FakeFetch::default());
    fetch.serve(CROSSWIRE, list());
    let repositories = Repositories::open(&config, &data, fetch.clone()).unwrap();
    Setup {
        core,
        repositories,
        fetch,
        dir,
    }
}

fn reopen(dir: &Path) -> Repositories {
    Repositories::open(
        &dir.join("config"),
        &dir.join("data"),
        Arc::new(FakeFetch::default()),
    )
    .unwrap()
}

#[test]
fn nothing_is_sent_before_the_notice_is_accepted() {
    let s = setup();
    for refresh in [false, true] {
        let e = s
            .repositories
            .catalog(&s.core.library, "crosswire", refresh)
            .unwrap_err();
        assert_eq!(e.code, ErrorCode::NoticeRequired);
    }
    assert!(s.fetch.asked().is_empty());
    s.repositories.accept_notice().unwrap();
    assert!(reopen(s.dir.path()).list().notice_accepted);
}

#[test]
fn a_list_shows_bibles_and_lexicons_with_their_state() {
    let s = setup();
    s.repositories.accept_notice().unwrap();
    let catalog = s
        .repositories
        .catalog(&s.core.library, "crosswire", false)
        .unwrap();
    assert_eq!(s.fetch.asked(), [CROSSWIRE]);
    let states: Vec<(&str, CatalogState)> = catalog
        .entries
        .iter()
        .map(|e| (e.id.as_str(), e.state))
        .collect();
    assert_eq!(
        states,
        [
            ("ASV", CatalogState::UpdateAvailable),
            ("Locked", CatalogState::NeedsKey),
            ("New", CatalogState::NotInstalled),
            ("Old", CatalogState::UnreadableFormat),
            ("Packed", CatalogState::UnreadableFormat),
            ("Tisch", CatalogState::Installed),
        ]
    );
    let new = &catalog.entries[2];
    assert_eq!(new.kind, ModuleKind::Bible);
    assert_eq!(new.size_bytes, Some(1234));
    assert_eq!(new.licence.as_deref(), Some("Public Domain"));
    assert_eq!((new.version.as_str(), new.language.as_str()), ("2.0", "en"));
    assert!(catalog.fetched_at > 0);
}

#[test]
fn the_saved_list_is_read_offline_and_kept_when_a_refresh_fails() {
    let s = setup();
    s.repositories.accept_notice().unwrap();
    let get = |refresh| {
        s.repositories
            .catalog(&s.core.library, "crosswire", refresh)
    };
    let first = get(false).unwrap();
    s.fetch.offline();
    let saved = get(false).unwrap();
    assert_eq!(saved.entries, first.entries);
    assert_eq!(saved.refresh_error, None);
    assert_eq!(s.fetch.asked().len(), 1);
    let failed = get(true).unwrap();
    assert_eq!(failed.entries, first.entries);
    assert_eq!(
        failed.refresh_error.unwrap().code,
        ErrorCode::RepositoryUnreachable
    );
    // A damaged answer does not replace the list either.
    s.fetch.serve(CROSSWIRE, b"not a list".to_vec());
    let damaged = get(true).unwrap();
    assert_eq!(damaged.refresh_error.unwrap().code, ErrorCode::BadCatalog);
    assert_eq!(get(false).unwrap().entries, first.entries);
}

#[test]
fn with_no_saved_list_a_failure_is_an_error() {
    let s = setup();
    s.repositories.accept_notice().unwrap();
    s.fetch.offline();
    let e = s
        .repositories
        .catalog(&s.core.library, "crosswire", false)
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::RepositoryUnreachable);
    let e = s
        .repositories
        .catalog(&s.core.library, "nowhere", false)
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::InvalidRepository);
}

#[test]
fn repositories_are_added_turned_off_removed_and_remembered() {
    let s = setup();
    let r = &s.repositories;
    let ids = |r: &Repositories| -> Vec<(String, bool)> {
        r.list()
            .repositories
            .into_iter()
            .map(|r| (r.id, r.enabled))
            .collect()
    };
    let start = [
        ("crosswire", true),
        ("ebible", true),
        ("crosswire-beta", false),
    ];
    assert_eq!(ids(r), start.map(|(i, on)| (i.to_owned(), on)));

    let added = r
        .add(
            " Mine ",
            "https://example.org/raw/",
            "https://example.org/zip",
        )
        .unwrap();
    assert_eq!(added.name, "Mine");
    assert_eq!(added.catalog_url, "https://example.org/raw");
    r.set_enabled("ebible", false).unwrap();
    r.set_enabled(&added.id, false).unwrap();
    assert_eq!(ids(&reopen(s.dir.path())), ids(r));
    assert_eq!(ids(r)[1], ("ebible".to_owned(), false));
    assert_eq!(ids(r)[3], (added.id.clone(), false));

    s.fetch
        .serve("https://example.org/raw/mods.d.tar.gz", list());
    r.accept_notice().unwrap();
    r.catalog(&s.core.library, &added.id, false).unwrap();
    let saved = s.dir.path().join("data/repositories").join(&added.id);
    assert!(saved.exists());
    r.remove(&added.id).unwrap();
    assert!(!saved.exists());
    assert_eq!(ids(r).len(), 3);
    assert_eq!(
        r.remove("crosswire").unwrap_err().code,
        ErrorCode::InvalidRepository
    );
}

#[test]
fn addresses_and_names_that_cannot_be_used_are_refused() {
    let s = setup();
    let good = "https://example.org/zip";
    for bad in [
        "http://example.org/raw",
        "ftp://example.org/raw",
        "example.org/raw",
        "https://",
        "https://user:pw@example.org/raw",
        "https://example.org/raw?a=1",
        "https://example.org/raw#a",
        "not an address",
    ] {
        for (catalog, package) in [(bad, good), (good, bad)] {
            let e = s.repositories.add("Mine", catalog, package).unwrap_err();
            assert_eq!(e.code, ErrorCode::InvalidRepository, "{bad}");
        }
    }
    for name in ["", "  ", "crosswire", &"x".repeat(61)] {
        let e = s.repositories.add(name, good, good).unwrap_err();
        assert_eq!(e.code, ErrorCode::InvalidRepository, "{name}");
    }
    assert_eq!(s.repositories.list().repositories.len(), 3);
}

#[test]
fn a_damaged_or_edited_file_is_not_trusted() {
    let s = setup();
    let file = s.dir.path().join("config/repositories.json");
    std::fs::write(&file, "{ not json").unwrap();
    assert_eq!(reopen(s.dir.path()).list().repositories.len(), 3);
    assert!(file.with_extension("json.bad").exists());

    let entry = |id: &str, url: &str| {
        format!(
            r#"{{"id":"{id}","name":"{id}","catalogUrl":"{url}","packageUrl":"{url}","enabled":true,"builtIn":true}}"#
        )
    };
    let json = format!(
        r#"{{"added":[{},{},{},{}]}}"#,
        entry("../out", "https://example.org"),
        entry("plain", "http://example.org"),
        entry("crosswire", "https://example.org"),
        entry("kept", "https://example.org"),
    );
    std::fs::write(&file, json).unwrap();
    let list = reopen(s.dir.path()).list().repositories;
    assert_eq!(list.len(), 4);
    assert_eq!((list[3].id.as_str(), list[3].built_in), ("kept", false));
}

#[test]
fn a_repository_removed_during_its_refresh_leaves_nothing_behind() {
    let s = setup();
    let r = Arc::new(s.repositories);
    r.accept_notice().unwrap();
    let url = "https://example.org/raw";
    s.fetch
        .serve("https://example.org/raw/mods.d.tar.gz", list());
    let first = r.add("First", url, url).unwrap();
    let (remover, id) = (r.clone(), first.id.clone());
    *s.fetch.during.lock().unwrap() = Some(Box::new(move || remover.remove(&id).unwrap()));
    let e = r.catalog(&s.core.library, &first.id, false).unwrap_err();
    assert_eq!(e.code, ErrorCode::InvalidRepository);
    assert!(!s
        .dir
        .path()
        .join("data/repositories")
        .join(&first.id)
        .exists());
    // Its id is not given to the next one.
    let second = r.add("Second", url, url).unwrap();
    assert_ne!(second.id, first.id);
}

#[test]
fn a_version_with_a_closing_dot_is_compared() {
    let s = setup();
    s.repositories.accept_notice().unwrap();
    // The installed ASV has no usable higher version than 4.0.2; the list says `4.1.`.
    let installed = s.dir.path().join("data/modules/mods.d");
    let file = std::fs::read_dir(&installed)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.file_name().unwrap().to_string_lossy().contains("asv"))
        .expect("the ASV conf");
    let text = String::from_utf8_lossy(&std::fs::read(&file).unwrap())
        .lines()
        .filter(|l| !l.starts_with("Version="))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&file, format!("{text}\nVersion=4.0.2\n")).unwrap();
    let asv = conf("ASV", "Version=4.1.\n");
    s.fetch
        .serve(CROSSWIRE, tar_gz(&[("mods.d/asv.conf", &asv)]));
    let catalog = s
        .repositories
        .catalog(&s.core.library, "crosswire", false)
        .unwrap();
    assert_eq!(catalog.entries[0].version, "4.1");
    assert_eq!(catalog.entries[0].state, CatalogState::UpdateAvailable);
}

#[test]
fn an_unknown_versification_cannot_be_used_yet() {
    let s = setup();
    s.repositories.accept_notice().unwrap();
    let odd = conf("Odd", "Versification=Nope\n");
    let synodal = conf("Syn", "Versification=SynodalP\n");
    s.fetch.serve(
        CROSSWIRE,
        tar_gz(&[("mods.d/odd.conf", &odd), ("mods.d/syn.conf", &synodal)]),
    );
    let catalog = s
        .repositories
        .catalog(&s.core.library, "crosswire", false)
        .unwrap();
    let states: Vec<_> = catalog.entries.iter().map(|e| e.state).collect();
    assert_eq!(
        states,
        [CatalogState::UnreadableFormat, CatalogState::NotInstalled]
    );
}
