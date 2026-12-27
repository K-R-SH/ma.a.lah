//! Module repositories: which there are, and what each one offers.
//!
//! The network is used only when a list is asked for the first time or refreshed, and never
//! before the user has accepted the notice about it (ADR 0011). Every list is kept, so it can be
//! read again with no network.
//!
//! An installed module takes updates from the repository it was downloaded from. One that was
//! imported or came with the app takes them from the first enabled repository whose saved list
//! has it.

mod catalog;
mod download;
mod fetch;
mod store;
pub(crate) mod version;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use catalog::{CatalogEntry, CatalogState};
pub use download::DownloadProgress;
pub use fetch::{Fetch, HttpFetch, Response};
pub use store::{Repository, RepositoryList};

use crate::error::{Error, ErrorCode, Result};
use crate::library::Library;

const CATALOG_FILE: &str = "mods.d.tar.gz";

/// What one repository offers this library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub repository: String,
    /// Sorted by id.
    pub entries: Vec<CatalogEntry>,
    /// When the list was fetched, in seconds since 1970.
    #[ts(type = "number")]
    pub fetched_at: u64,
    /// Why a refresh failed, when the list shown is the saved one.
    pub refresh_error: Option<Error>,
}

pub struct Repositories {
    store: Mutex<store::Store>,
    /// `<data>/repositories`: one folder per repository, with its saved list.
    cache: PathBuf,
    fetch: Arc<dyn Fetch>,
    /// One saved list is written at a time. Never held while the network is used.
    writing: Mutex<()>,
    /// `<data>/downloads`: packages on their way in.
    downloads: PathBuf,
    /// The cancel flag of the running download, if there is one.
    running: Mutex<Option<Arc<AtomicBool>>>,
    /// Makes each part file's name new, as a cancelled reader may still hold the last one.
    started: AtomicU64,
}

/// Frees the one download place when a download ends, however it ends.
struct Running<'a>(&'a Repositories);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        *self.0.running.lock().unwrap() = None;
    }
}

impl Repositories {
    pub fn open(config_dir: &Path, data_dir: &Path, fetch: Arc<dyn Fetch>) -> Result<Repositories> {
        // What a download left behind when the app stopped.
        let downloads = data_dir.join("downloads");
        let _ = std::fs::remove_dir_all(&downloads);
        Ok(Repositories {
            store: Mutex::new(store::Store::open(config_dir)?),
            cache: data_dir.join("repositories"),
            fetch,
            writing: Mutex::new(()),
            downloads,
            running: Mutex::new(None),
            started: AtomicU64::new(0),
        })
    }

    pub fn list(&self) -> RepositoryList {
        self.store.lock().unwrap().list()
    }

    /// The user has read the notice: requests may be sent from now on.
    pub fn accept_notice(&self) -> Result<()> {
        self.store.lock().unwrap().accept_notice()
    }

    pub fn add(&self, name: &str, catalog_url: &str, package_url: &str) -> Result<Repository> {
        self.store
            .lock()
            .unwrap()
            .add(name, catalog_url, package_url)
    }

    pub fn set_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        self.store.lock().unwrap().set_enabled(id, enabled)
    }

    /// Remove a repository the user added, with its saved list. Its modules stay installed.
    pub fn remove(&self, id: &str) -> Result<()> {
        self.store.lock().unwrap().remove(id)?;
        let _writing = self.writing.lock().unwrap();
        match std::fs::remove_dir_all(self.cache.join(id)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(Error::io("delete the saved module list", e))
            }
            _ => Ok(()),
        }
    }

    /// The modules a repository offers. The saved list is used unless `refresh` is set or there
    /// is none. A refresh that fails leaves the saved list and says why in `refresh_error`.
    pub fn catalog(&self, library: &Library, id: &str, refresh: bool) -> Result<Catalog> {
        let repository = self.store.lock().unwrap().get(id)?;
        let file = self.cache.join(&repository.id).join(CATALOG_FILE);
        let saved = read_saved(&file);
        let mut refresh_error = None;
        let (modules, fetched_at) = match saved {
            Some(saved) if !refresh => saved,
            saved => match self.fetch_list(&repository, &file) {
                Ok(fresh) => fresh,
                Err(e) => {
                    let Some(saved) = saved else { return Err(e) };
                    refresh_error = Some(e);
                    saved
                }
            },
        };
        self.describe(library, repository, &modules, fetched_at, refresh_error)
    }

    /// The modules of a repository's saved list, with no request. `None` if it has none.
    pub fn saved_catalog(&self, library: &Library, id: &str) -> Result<Option<Catalog>> {
        let repository = self.store.lock().unwrap().get(id)?;
        read_saved(&self.saved_list(&repository.id))
            .map(|(modules, at)| self.describe(library, repository, &modules, at, None))
            .transpose()
    }

    /// What a list offers this library.
    fn describe(
        &self,
        library: &Library,
        repository: Repository,
        modules: &[jsword_rs::module::ModuleInfo],
        fetched_at: u64,
        refresh_error: Option<Error>,
    ) -> Result<Catalog> {
        let installed: BTreeMap<String, (String, String)> = library
            .discover()?
            .iter()
            .map(|m| {
                let version = m.conf.get("Version").unwrap_or(version::DEFAULT);
                let id = m.id().to_owned();
                (id.to_ascii_lowercase(), (id, version.to_owned()))
            })
            .collect();
        let mut entries = catalog::entries(modules, &installed);
        self.keep_updates_from(&repository.id, &mut entries);
        for entry in &mut entries {
            if entry.state != CatalogState::UpdateAvailable {
                entry.installed_version = None;
            }
        }
        Ok(Catalog {
            repository: repository.id,
            entries,
            fetched_at,
            refresh_error,
        })
    }

    /// Leave "update available" only on the entries this repository may update.
    fn keep_updates_from(&self, repository: &str, entries: &mut [CatalogEntry]) {
        let all = self.list().repositories;
        // The saved lists of the repositories ahead of this one, read once when first needed.
        let mut ahead: Option<BTreeSet<String>> = None;
        for entry in entries {
            if entry.state != CatalogState::UpdateAvailable {
                continue;
            }
            let origin = self
                .store
                .lock()
                .unwrap()
                .origin(&entry.id)
                .filter(|o| all.iter().any(|r| &r.id == o));
            let may = match origin {
                Some(origin) => origin == repository,
                None => {
                    let ahead = ahead.get_or_insert_with(|| {
                        all.iter()
                            .filter(|r| r.enabled)
                            .take_while(|r| r.id != repository)
                            .filter_map(|r| read_saved(&self.saved_list(&r.id)))
                            .flat_map(|(modules, _)| modules)
                            .map(|m| m.id().to_ascii_lowercase())
                            .collect()
                    });
                    !ahead.contains(&entry.id.to_ascii_lowercase())
                }
            };
            if !may {
                entry.state = CatalogState::Installed;
            }
        }
    }

    fn saved_list(&self, id: &str) -> PathBuf {
        self.cache.join(id).join(CATALOG_FILE)
    }

    /// Download a module and put it in the library, installing or updating it. One download runs
    /// at a time. `progress` is called on this thread as bytes arrive.
    pub fn download(
        &self,
        library: &Library,
        repository: &str,
        module: &str,
        mut progress: impl FnMut(DownloadProgress),
    ) -> Result<()> {
        let cancel = Arc::new(AtomicBool::new(false));
        let _running = {
            let mut running = self.running.lock().unwrap();
            if running.is_some() {
                return Err(Error::new(ErrorCode::Busy, "Another download is running."));
            }
            *running = Some(cancel.clone());
            Running(self)
        };
        if !self.list().notice_accepted {
            return Err(notice_required());
        }
        let from = self.store.lock().unwrap().get(repository)?;
        if !from.enabled {
            return Err(Error::new(
                ErrorCode::InvalidRepository,
                format!("{} is turned off.", from.name),
            ));
        }
        // Only what the list offers is asked for, so the id is safe in a path and an address.
        let catalog = self.catalog(library, repository, false)?;
        let refused = |code, why: &str| Err(Error::new(code, format!("{module} {why}.")));
        match catalog
            .entries
            .iter()
            .find(|e| e.id == module)
            .map(|e| e.state)
        {
            Some(CatalogState::NotInstalled | CatalogState::UpdateAvailable) => {}
            Some(CatalogState::Installed) => {
                return refused(
                    ErrorCode::DownloadFailed,
                    "is already installed and up to date",
                )
            }
            Some(CatalogState::NeedsKey) => {
                return refused(ErrorCode::NeedsKey, "is locked and needs a key")
            }
            Some(CatalogState::UnreadableFormat) => {
                return refused(
                    ErrorCode::UnreadableModule,
                    "is in a format the app cannot read yet",
                )
            }
            None => return refused(ErrorCode::ModuleNotFound, "is not in this repository"),
        }
        std::fs::create_dir_all(&self.downloads)
            .map_err(|e| Error::io("create the download folder", e))?;
        let n = self.started.fetch_add(1, Ordering::Relaxed);
        let part = download::fetch_to(
            self.fetch.clone(),
            format!("{}/{module}.zip", from.package_url),
            self.downloads.join(format!("{module}-{n}.part")),
            &cancel,
            download::MAX_BYTES,
            &mut |received, total| {
                progress(DownloadProgress {
                    module: module.to_owned(),
                    received,
                    total,
                })
            },
        )?;
        library.install_downloaded(module, &part.0, &|| match cancel.load(Ordering::Relaxed) {
            true => Err(download::cancelled()),
            false => Ok(()),
        })?;
        self.store
            .lock()
            .unwrap()
            .set_origin(module, Some(&from.id))
    }

    /// Stop the running download. Once its files are going into the library it is not stopped.
    pub fn cancel_download(&self) {
        if let Some(cancel) = self.running.lock().unwrap().as_ref() {
            cancel.store(true, Ordering::Relaxed);
        }
    }

    /// The user removed a module: where it came from no longer matters.
    pub(crate) fn forget_origin(&self, module: &str) {
        // If this cannot be saved, the record stays; it only chooses where an update comes from.
        let _ = self.store.lock().unwrap().set_origin(module, None);
    }

    /// Fetch a list, check all of it, and only then save it over the old one.
    fn fetch_list(
        &self,
        repository: &Repository,
        file: &Path,
    ) -> Result<(Vec<jsword_rs::module::ModuleInfo>, u64)> {
        if !self.list().notice_accepted {
            return Err(notice_required());
        }
        let limits = catalog::Limits::default();
        let response = self
            .fetch
            .get(&format!("{}/{CATALOG_FILE}", repository.catalog_url))?;
        let mut bytes = Vec::new();
        response
            .body
            .take(limits.compressed + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| {
                Error::new(
                    ErrorCode::RepositoryUnreachable,
                    format!("The connection was lost: {e}."),
                )
            })?;
        let modules = catalog::parse(&bytes, limits)?;
        let _writing = self.writing.lock().unwrap();
        // It may have been removed while the list was on its way.
        self.store.lock().unwrap().get(&repository.id)?;
        let tmp = file.with_extension("gz.tmp");
        std::fs::create_dir_all(file.parent().expect("the list is in a folder"))
            .and_then(|()| std::fs::write(&tmp, &bytes))
            .and_then(|()| std::fs::rename(&tmp, file))
            .map_err(|e| Error::io("save the module list", e))?;
        Ok((modules, fetched_at(file)))
    }
}

fn notice_required() -> Error {
    Error::new(
        ErrorCode::NoticeRequired,
        "Nothing is downloaded before the notice about it has been accepted.",
    )
}

/// The saved list, if there is one and it still reads.
fn read_saved(file: &Path) -> Option<(Vec<jsword_rs::module::ModuleInfo>, u64)> {
    let bytes = std::fs::read(file).ok()?;
    let modules = catalog::parse(&bytes, catalog::Limits::default()).ok()?;
    Some((modules, fetched_at(file)))
}

fn fetched_at(file: &Path) -> u64 {
    std::fs::metadata(file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}
