#![allow(
    clippy::case_sensitive_file_extension_comparisons,
    clippy::format_collect,
    clippy::let_underscore_must_use,
    clippy::unwrap_in_result,
    clippy::unwrap_used,
    reason = "test helpers may panic, and a panic fails the test"
)]

mod common;

use std::io::Read;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use common::{files_under, fixtures, module_file_list, tar_gz, FakeFetch, ZipBuilder};
use step_core::repository::Response;
use step_core::{CatalogState, Dirs, ErrorCode, Fetch, IndexState, Result, StepCore};

const RAW: &str = "https://crosswire.org/ftpmirror/pub/sword/raw/mods.d.tar.gz";
const ZIPS: &str = "https://crosswire.org/ftpmirror/pub/sword/packages/rawzip";
const EBIBLE: &str = "https://ebible.org/sword/mods.d.tar.gz";
const EBIBLE_ZIPS: &str = "https://ebible.org/sword/zip";

fn conf_path(id: &str) -> String {
    module_file_list(&[id])
        .into_iter()
        .find(|f| f.ends_with(".conf"))
        .unwrap()
}

/// The fixture module's conf, saying it is this version.
fn conf(id: &str, version: &str) -> String {
    let bytes = std::fs::read(fixtures().join(conf_path(id))).unwrap();
    let text: String = String::from_utf8_lossy(&bytes)
        .lines()
        .filter(|l| !l.starts_with("Version="))
        .map(|l| format!("{l}\n"))
        .collect();
    format!("{text}Version={version}\n")
}

/// The package of a fixture module as a repository would serve it.
fn package(id: &str, version: &str) -> Vec<u8> {
    let mut zip = ZipBuilder::new();
    for rel in module_file_list(&[id]) {
        let data = if rel.ends_with(".conf") {
            conf(id, version).into_bytes()
        } else {
            std::fs::read(fixtures().join(&rel)).unwrap()
        };
        zip = zip.file(&rel, &data);
    }
    zip.finish()
}

fn list(modules: &[(&str, &str)]) -> Vec<u8> {
    let confs: Vec<(String, String)> = modules
        .iter()
        .map(|(id, v)| (conf_path(id), conf(id, v)))
        .collect();
    let confs: Vec<(&str, &str)> = confs.iter().map(|(n, c)| (&**n, &**c)).collect();
    tar_gz(&confs)
}

struct Setup {
    core: StepCore,
    fetch: Arc<FakeFetch>,
    dir: tempfile::TempDir,
}

fn dirs(dir: &tempfile::TempDir) -> Dirs {
    Dirs {
        data: dir.path().join("data"),
        config: dir.path().join("config"),
        bundled: None,
    }
}

fn setup_with(installed: &[&str]) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    common::copy_modules(&dirs(&dir).data.join("modules"), installed);
    let fetch = Arc::new(FakeFetch::default());
    let core = StepCore::open_with(dirs(&dir), fetch.clone()).unwrap();
    core.repositories.accept_notice().unwrap();
    Setup { core, fetch, dir }
}

impl Setup {
    fn download(&self, repository: &str, id: &str) -> Result<()> {
        self.core
            .repositories
            .download(&self.core.library, repository, id, |_| {})
    }

    fn state(&self, repository: &str, id: &str) -> CatalogState {
        self.core
            .repositories
            .catalog(&self.core.library, repository, true)
            .unwrap()
            .entries
            .into_iter()
            .find(|e| e.id == id)
            .unwrap()
            .state
    }

    fn installed(&self) -> Vec<String> {
        let list = self.core.library.list().unwrap();
        list.into_iter().map(|m| m.id).collect()
    }

    /// Every file under the data folder that belongs to the library or a download.
    fn module_files(&self) -> Vec<String> {
        let data = dirs(&self.dir).data;
        ["modules", "downloads"]
            .iter()
            .flat_map(|d| {
                files_under(&data.join(d))
                    .into_iter()
                    .map(move |f| format!("{d}/{f}"))
            })
            .collect()
    }

    fn wait_for_index(&self, module: &str) {
        let start = Instant::now();
        while self.core.search.index_status(module).unwrap().state != IndexState::Ready {
            assert!(start.elapsed() < Duration::from_secs(60), "no index");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn index_folders(&self, module: &str) -> Vec<String> {
        let dir = dirs(&self.dir).data.join("indexes").join(module);
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        entries
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }
}

#[test]
fn a_download_installs_the_module_and_leaves_no_part_file() {
    let s = setup_with(&["ASV"]);
    s.fetch.serve(RAW, list(&[("Tisch", "1.0")]));
    let zip = package("Tisch", "1.0");
    s.fetch.serve(&format!("{ZIPS}/Tisch.zip"), zip.clone());
    let mut seen = Vec::new();
    s.core
        .repositories
        .download(&s.core.library, "crosswire", "Tisch", |p| seen.push(p))
        .unwrap();
    assert_eq!(s.installed(), ["ASV", "Tisch"]);
    let last = seen.last().unwrap();
    assert_eq!(last.module, "Tisch");
    assert_eq!(last.received, zip.len() as u64);
    assert_eq!(last.total, Some(zip.len() as u64));
    assert!(!s
        .module_files()
        .iter()
        .any(|f| f.contains(".part") || f.contains(".staging") || f.contains(".backup")));
    assert_eq!(s.state("crosswire", "Tisch"), CatalogState::Installed);
    let e = s.download("crosswire", "Tisch").unwrap_err();
    assert_eq!(e.code, ErrorCode::DownloadFailed);
}

#[test]
fn a_package_that_is_not_the_module_asked_for_installs_nothing() {
    let s = setup_with(&["ASV"]);
    s.fetch.serve(RAW, list(&[("Tisch", "1.0")]));
    let before = s.module_files();
    let both = {
        let mut zip = ZipBuilder::new();
        for rel in module_file_list(&["Tisch", "ASV"]) {
            zip = zip.file(&rel, &std::fs::read(fixtures().join(&rel)).unwrap());
        }
        zip.finish()
    };
    let escaping = ZipBuilder::new()
        .file("mods.d/tisch.conf", conf("Tisch", "1.0").as_bytes())
        .file("../outside", b"x")
        .finish();
    for (zip, code) in [
        (package("ASV", "1.0"), ErrorCode::DownloadMismatch),
        (both, ErrorCode::DownloadMismatch),
        (escaping, ErrorCode::UnsafePath),
        (b"not a zip".to_vec(), ErrorCode::BadArchive),
    ] {
        s.fetch.serve(&format!("{ZIPS}/Tisch.zip"), zip);
        assert_eq!(s.download("crosswire", "Tisch").unwrap_err().code, code);
        assert_eq!(s.module_files(), before);
    }
}

#[test]
fn what_cannot_be_downloaded_is_not_asked_for() {
    let s = setup_with(&["ASV"]);
    s.fetch.serve(RAW, list(&[("Tisch", "1.0")]));
    for (repository, id, code) in [
        ("crosswire", "Nope", ErrorCode::ModuleNotFound),
        ("crosswire", "../x", ErrorCode::ModuleNotFound),
        ("crosswire-beta", "Tisch", ErrorCode::InvalidRepository),
        ("nope", "Tisch", ErrorCode::InvalidRepository),
    ] {
        assert_eq!(s.download(repository, id).unwrap_err().code, code, "{id}");
    }
    assert!(s.fetch.asked().iter().all(|u| !u.ends_with(".zip")));
    // The server has no package.
    let e = s.download("crosswire", "Tisch").unwrap_err();
    assert_eq!(e.code, ErrorCode::RepositoryUnreachable);

    let dir = tempfile::tempdir().unwrap();
    let fetch = Arc::new(FakeFetch::default());
    let core = StepCore::open_with(dirs(&dir), fetch.clone()).unwrap();
    let e = core
        .repositories
        .download(&core.library, "crosswire", "Tisch", |_| {})
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::NoticeRequired);
    assert_eq!(fetch.asked(), Vec::<String>::new());
}

/// Serves the list, and a package whose body stops half way until the test lets go.
struct Hanging {
    list: Vec<u8>,
    release: Mutex<Option<mpsc::Receiver<()>>>,
}

struct Stuck(mpsc::Receiver<()>);

impl Read for Stuck {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        let _ = self.0.recv();
        Err(std::io::Error::other("connection reset"))
    }
}

impl Fetch for Hanging {
    fn get(&self, url: &str) -> Result<Response> {
        let body: Box<dyn Read + Send> = if url.ends_with(".zip") {
            let release = self.release.lock().unwrap().take().unwrap();
            Box::new(std::io::Cursor::new(vec![0; 100]).chain(Stuck(release)))
        } else {
            Box::new(std::io::Cursor::new(self.list.clone()))
        };
        Ok(Response { length: None, body })
    }
}

#[test]
fn a_hung_download_can_be_cancelled_and_only_one_runs_at_a_time() {
    for cancel in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let (release, held) = mpsc::channel();
        let fetch = Arc::new(Hanging {
            list: list(&[("Tisch", "1.0")]),
            release: Mutex::new(Some(held)),
        });
        let core = StepCore::open_with(dirs(&dir), fetch).unwrap();
        core.repositories.accept_notice().unwrap();
        let downloads = dirs(&dir).data.join("downloads");
        let mut release = Some(release);
        let e = std::thread::scope(|scope| {
            let (started, has_started) = mpsc::channel();
            let running = scope.spawn({
                let core = &core;
                move || {
                    core.repositories
                        .download(&core.library, "crosswire", "Tisch", |_| {
                            let _ = started.send(());
                        })
                }
            });
            has_started.recv().unwrap();
            let e = core
                .repositories
                .download(&core.library, "crosswire", "Tisch", |_| {})
                .unwrap_err();
            assert_eq!(e.code, ErrorCode::Busy);
            if cancel {
                core.repositories.cancel_download();
            } else {
                drop(release.take()); // the connection is lost
            }
            running.join().unwrap().unwrap_err()
        });
        let expected = if cancel {
            ErrorCode::DownloadCancelled
        } else {
            ErrorCode::DownloadFailed
        };
        assert_eq!(e.code, expected);
        // Once the abandoned reader ends, its file is gone.
        drop(release);
        let start = Instant::now();
        while !files_under(&downloads).is_empty() {
            assert!(start.elapsed() < Duration::from_secs(10), "part file left");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            core.library.list().unwrap(),
            Vec::<step_core::ModuleSummary>::new()
        );
    }
}

#[test]
fn an_update_replaces_the_module_and_rebuilds_its_index() {
    let s = setup_with(&["ASV", "Tisch"]);
    s.core.search.sync().unwrap();
    s.wait_for_index("ASV");
    let old_index = s.index_folders("ASV");
    s.fetch.serve(RAW, list(&[("ASV", "99.0")]));
    assert_eq!(s.state("crosswire", "ASV"), CatalogState::UpdateAvailable);

    // A download that fails leaves the old version, which still opens.
    let before = s.module_files();
    s.fetch
        .serve(&format!("{ZIPS}/ASV.zip"), b"broken".to_vec());
    s.download("crosswire", "ASV").unwrap_err();
    assert_eq!(s.module_files(), before);

    // Nor does a package older than what is installed.
    s.fetch
        .serve(&format!("{ZIPS}/ASV.zip"), package("ASV", "0.1"));
    s.download("crosswire", "ASV").unwrap_err();
    assert_eq!(s.module_files(), before);

    s.fetch
        .serve(&format!("{ZIPS}/ASV.zip"), package("ASV", "99.0"));
    s.download("crosswire", "ASV").unwrap();
    assert_eq!(s.state("crosswire", "ASV"), CatalogState::Installed);
    let installed =
        std::fs::read_to_string(dirs(&s.dir).data.join("modules").join(conf_path("ASV")));
    assert!(installed.unwrap().contains("Version=99.0"));
    assert!(!s
        .module_files()
        .iter()
        .any(|f| f.contains(".backup") || f.contains(".staging")));
    s.wait_for_index("ASV");
    let new_index = s.index_folders("ASV");
    assert_eq!(new_index.len(), 1);
    assert_ne!(new_index, old_index);

    // Removing it then takes the index with it.
    s.core.library.remove("ASV").unwrap();
    assert_eq!(s.index_folders("ASV"), Vec::<String>::new());
}

#[test]
fn a_module_takes_updates_from_where_it_came_from() {
    let s = setup_with(&["ASV"]);
    s.fetch.serve(RAW, list(&[("Tisch", "1.0")]));
    s.fetch.serve(EBIBLE, list(&[("Tisch", "1.0")]));
    s.fetch
        .serve(&format!("{EBIBLE_ZIPS}/Tisch.zip"), package("Tisch", "1.0"));
    s.download("ebible", "Tisch").unwrap();

    s.fetch.serve(RAW, list(&[("Tisch", "2.0")]));
    s.fetch.serve(EBIBLE, list(&[("Tisch", "2.0")]));
    assert_eq!(s.state("crosswire", "Tisch"), CatalogState::Installed);
    assert_eq!(s.state("ebible", "Tisch"), CatalogState::UpdateAvailable);
    let e = s.download("crosswire", "Tisch").unwrap_err();
    assert_eq!(e.code, ErrorCode::DownloadFailed);

    // Imported, it takes them from the first repository that has it.
    s.core.library.remove("Tisch").unwrap();
    let zip = s.dir.path().join("tisch.zip");
    std::fs::write(&zip, package("Tisch", "1.0")).unwrap();
    s.core.library.import(&zip, |_| {}).unwrap();
    assert_eq!(s.state("crosswire", "Tisch"), CatalogState::UpdateAvailable);
    assert_eq!(s.state("ebible", "Tisch"), CatalogState::Installed);
    s.core.repositories.set_enabled("crosswire", false).unwrap();
    assert_eq!(s.state("ebible", "Tisch"), CatalogState::UpdateAvailable);
}

/// Tisch's package and conf with its `DataPath` rewritten; the data files stay where they were.
fn tisch_with_path(path: &str) -> Vec<u8> {
    let mut zip = ZipBuilder::new();
    for rel in module_file_list(&["Tisch"]) {
        let data = if rel.ends_with(".conf") {
            with_path(&conf("Tisch", "1.0"), path).into_bytes()
        } else {
            std::fs::read(fixtures().join(&rel)).unwrap()
        };
        zip = zip.file(&rel, &data);
    }
    zip.finish()
}

fn with_path(conf: &str, path: &str) -> String {
    conf.lines()
        .map(|l| {
            if l.starts_with("DataPath=") {
                format!("DataPath={path}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect()
}

/// The `DataPath` of a fixture module, without its closing `/`.
fn data_path(id: &str) -> String {
    conf(id, "1.0")
        .lines()
        .find_map(|l| l.strip_prefix("DataPath="))
        .unwrap()
        .trim_end_matches('/')
        .to_owned()
}

#[test]
fn a_module_cannot_claim_the_folders_of_others() {
    let s = setup_with(&["ASV"]);
    s.fetch.serve(RAW, list(&[("Tisch", "1.0")]));
    let before = s.module_files();
    for path in ["./modules/", "./modules/texts/", "./modules/texts/ztext/"] {
        s.fetch
            .serve(&format!("{ZIPS}/Tisch.zip"), tisch_with_path(path));
        let e = s.download("crosswire", "Tisch").unwrap_err();
        assert_eq!(e.code, ErrorCode::DownloadFailed, "{path}");
        assert_eq!(s.module_files(), before, "{path}");

        let zip = s.dir.path().join("bad.zip");
        std::fs::write(&zip, tisch_with_path(path)).unwrap();
        let report = s.core.library.import(&zip, |_| {}).unwrap();
        assert!(report.imported.is_empty(), "{path}");
        assert_eq!(s.module_files(), before, "{path}");
    }
}

#[test]
fn removing_a_module_that_claims_everything_keeps_the_others() {
    // As an earlier version of the app could have imported it.
    let s = setup_with(&["ASV", "FxEnglish"]);
    let modules = dirs(&s.dir).data.join("modules");
    std::fs::write(
        modules.join("mods.d/tisch.conf"),
        with_path(&conf("Tisch", "1.0"), "./modules/"),
    )
    .unwrap();
    let before = s.module_files();
    s.core.library.remove("Tisch").unwrap();
    let mut expected = before;
    expected.retain(|f| !f.ends_with("tisch.conf"));
    assert_eq!(s.module_files(), expected);
}

#[test]
fn a_data_path_without_a_closing_slash_installs() {
    let s = setup_with(&["ASV"]);
    s.fetch.serve(RAW, list(&[("Tisch", "1.0")]));
    s.fetch.serve(
        &format!("{ZIPS}/Tisch.zip"),
        tisch_with_path(&data_path("Tisch")),
    );
    s.download("crosswire", "Tisch").unwrap();
    assert_eq!(s.installed(), ["ASV", "Tisch"]);
}

#[test]
fn no_update_is_offered_under_a_differently_spelled_id() {
    let s = setup_with(&["ASV", "Tisch"]);
    let other = conf("Tisch", "99.0").replace("[Tisch]", "[TISCH]");
    s.fetch.serve(RAW, tar_gz(&[(&conf_path("Tisch"), &other)]));
    assert_eq!(s.state("crosswire", "TISCH"), CatalogState::Installed);
}

#[test]
fn a_download_cancelled_while_waiting_for_an_import_installs_nothing() {
    let s = setup_with(&["ASV"]);
    s.fetch.serve(RAW, list(&[("Tisch", "1.0")]));
    let package_bytes = package("Tisch", "1.0");
    let size = package_bytes.len() as u64;
    s.fetch.serve(&format!("{ZIPS}/Tisch.zip"), package_bytes);
    let source = s.dir.path().join("kjv.zip");
    std::fs::write(&source, package("FxEnglish", "1.0")).unwrap();
    let core = &s.core;
    let e = std::thread::scope(|scope| {
        let (holding, held) = mpsc::channel();
        let (release, wait) = mpsc::channel::<()>();
        scope.spawn(move || {
            let mut first = true;
            core.library
                .import(&source, |_| {
                    if std::mem::take(&mut first) {
                        holding.send(()).unwrap();
                        wait.recv().unwrap();
                    }
                })
                .unwrap();
        });
        held.recv().unwrap();
        let (arrived, has_arrived) = mpsc::channel();
        let download = scope.spawn(move || {
            core.repositories
                .download(&core.library, "crosswire", "Tisch", |p| {
                    if p.received == size {
                        let _ = arrived.send(());
                    }
                })
        });
        has_arrived.recv().unwrap();
        std::thread::sleep(Duration::from_millis(200));
        core.repositories.cancel_download();
        release.send(()).unwrap();
        download.join().unwrap().unwrap_err()
    });
    assert_eq!(e.code, ErrorCode::DownloadCancelled);
    assert_eq!(s.installed(), ["ASV", "FxEnglish"]);
}

#[test]
fn a_saved_list_is_read_without_a_request() {
    let s = setup_with(&["ASV"]);
    let none = s
        .core
        .repositories
        .saved_catalog(&s.core.library, "crosswire");
    assert_eq!(none.unwrap(), None);
    s.fetch.serve(RAW, list(&[("ASV", "99.0")]));
    s.state("crosswire", "ASV");
    let asked = s.fetch.asked().len();
    let saved = s
        .core
        .repositories
        .saved_catalog(&s.core.library, "crosswire")
        .unwrap()
        .unwrap();
    assert_eq!(saved.entries[0].installed_version.as_deref(), Some("2.0"));
    assert_eq!(s.fetch.asked().len(), asked);
}
