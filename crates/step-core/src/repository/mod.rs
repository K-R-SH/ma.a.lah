//! Module repositories: which there are, and what each one offers.
//!
//! The network is used only when a list is asked for the first time or refreshed, and never
//! before the user has accepted the notice about it (ADR 0011). Every list is kept, so it can be
//! read again with no network.

mod catalog;
mod fetch;
mod store;
mod version;

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use catalog::{CatalogEntry, CatalogState};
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
}

impl Repositories {
    pub fn open(config_dir: &Path, data_dir: &Path, fetch: Arc<dyn Fetch>) -> Result<Repositories> {
        Ok(Repositories {
            store: Mutex::new(store::Store::open(config_dir)?),
            cache: data_dir.join("repositories"),
            fetch,
            writing: Mutex::new(()),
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
        let installed: BTreeMap<String, String> = library
            .discover()?
            .iter()
            .map(|m| {
                let version = m.conf.get("Version").unwrap_or(version::DEFAULT);
                (m.id().to_ascii_lowercase(), version.to_owned())
            })
            .collect();
        Ok(Catalog {
            repository: repository.id,
            entries: catalog::entries(&modules, &installed),
            fetched_at,
            refresh_error,
        })
    }

    /// Fetch a list, check all of it, and only then save it over the old one.
    fn fetch_list(
        &self,
        repository: &Repository,
        file: &Path,
    ) -> Result<(Vec<jsword_rs::module::ModuleInfo>, u64)> {
        if !self.list().notice_accepted {
            return Err(Error::new(
                ErrorCode::NoticeRequired,
                "Nothing is downloaded before the notice about it has been accepted.",
            ));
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
