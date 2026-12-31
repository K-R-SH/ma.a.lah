//! Where the reader was: the last place and the versions shown, kept in `reading.json`.
//!
//! The file is small and the app can do without it, so a missing or unreadable file gives the
//! defaults. What the file says is checked against the library before it is used
//! ([`Library::resolve_reading_state`]): a version that was removed is dropped and a place that
//! does not exist falls back to the start of John.

use crate::cleanup;
use crate::sync::Locked;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use crate::error::{Error, Result};
use crate::library::{kind_of, Library, ModuleKind};
use crate::reading::{Place, MAX_VERSIONS};

const FILE_NAME: &str = "reading.json";
const FILE_VERSION: u32 = 1;
/// The Bible opened on a first start, when it is installed.
const DEFAULT_BIBLE: &str = "BSB";

/// How the versions are laid out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ReadingView {
    /// The text as it is, in columns when there are several versions.
    #[default]
    Normal,
    /// Each verse, then that verse in each version.
    Interleaved,
    /// Word by word, with what stands behind each word under it.
    Interlinear,
}

/// A view this version does not know (the file of a later one) reads as the normal view.
impl<'de> Deserialize<'de> for ReadingView {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<ReadingView, D::Error> {
        Ok(match serde_json::Value::deserialize(d)?.as_str() {
            Some("interleaved") => ReadingView::Interleaved,
            Some("interlinear") => ReadingView::Interlinear,
            _ => ReadingView::Normal,
        })
    }
}

/// What the Reader remembers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct ReadingState {
    /// The versions shown, in order; the first is the one the Reader shows. Empty means "pick one".
    pub modules: Vec<String>,
    /// The versions last shown side by side. It stays while one version is read alone.
    pub compared: Vec<String>,
    /// Show the versions side by side. Needs at least two.
    pub parallel: bool,
    /// The place, in the numbering of the first version. `None` means "the start of John".
    pub place: Option<Place>,
    /// Interleaved needs at least two versions.
    pub view: ReadingView,
    /// Mark where the other versions differ from the first.
    pub differences: bool,
}

#[derive(Serialize, Deserialize)]
struct File {
    version: u32,
    #[serde(flatten)]
    state: ReadingState,
}

/// The file and its in-memory copy.
pub struct ReadingStore {
    path: PathBuf,
    state: Mutex<ReadingState>,
}

impl ReadingStore {
    /// Read `<config>/reading.json`. A missing file gives the defaults, and so does one that is
    /// not valid, which is renamed to `reading.json.bad`.
    pub fn open(config_dir: &Path) -> Result<ReadingStore> {
        std::fs::create_dir_all(config_dir)
            .map_err(|e| Error::io("create the settings folder", e))?;
        let path = config_dir.join(FILE_NAME);
        let state = match std::fs::read(&path) {
            Ok(bytes) => {
                if let Ok(f) = serde_json::from_slice::<File>(&bytes) {
                    f.state
                } else {
                    let bad = config_dir.join(format!("{FILE_NAME}.bad"));
                    cleanup::report("put the unreadable file aside", std::fs::rename(&path, bad));
                    ReadingState::default()
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => ReadingState::default(),
            Err(e) => return Err(Error::io("read the reading state", e)),
        };
        Ok(ReadingStore {
            path,
            state: Mutex::new(state),
        })
    }

    pub fn get(&self) -> ReadingState {
        self.state.locked().clone()
    }

    /// Save, then apply. The write goes to a temporary file that is renamed over the real one.
    pub fn set(&self, state: ReadingState) -> Result<()> {
        let mut current = self.state.locked();
        let tmp = self.path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(&File {
            version: FILE_VERSION,
            state: state.clone(),
        })
        .map_err(|e| Error::io("write the reading state", e.into()))?;
        std::fs::write(&tmp, text).map_err(|e| Error::io("write the reading state", e))?;
        std::fs::rename(&tmp, &self.path).map_err(|e| Error::io("save the reading state", e))?;
        *current = state;
        Ok(())
    }
}

impl Library {
    /// Make a remembered state usable: keep only versions that are installed Bibles (at most
    /// four, no repeats), choose a default version when none is left, put the place somewhere that
    /// exists, and turn Parallel off when fewer than two versions remain.
    pub fn resolve_reading_state(&self, state: ReadingState) -> Result<ReadingState> {
        let bibles: Vec<String> = self
            .discover()?
            .iter()
            .filter(|i| kind_of(i) == ModuleKind::Bible)
            .map(|i| i.id().to_owned())
            .collect();
        let installed = |list: &[String]| {
            let mut kept: Vec<String> = Vec::new();
            for m in list {
                if bibles.contains(m) && !kept.contains(m) && kept.len() < MAX_VERSIONS {
                    kept.push(m.clone());
                }
            }
            kept
        };
        let mut modules = installed(&state.modules);
        let compared = installed(&state.compared);
        if modules.is_empty() {
            let default = bibles
                .iter()
                .find(|b| b.as_str() == DEFAULT_BIBLE)
                .or_else(|| bibles.first());
            match default {
                Some(d) => modules.push(d.clone()),
                None => {
                    return Ok(ReadingState {
                        modules,
                        compared,
                        parallel: false,
                        place: state.place,
                        view: state.view,
                        differences: state.differences,
                    })
                }
            }
        }
        #[expect(
            clippy::indexing_slicing,
            reason = "a default was added above when the list was empty"
        )]
        let books = self.books(&modules[0])?;
        let valid = |p: &Place| {
            books
                .iter()
                .any(|b| b.osis == p.book && (1..=b.chapters).contains(&p.chapter))
        };
        let place = state.place.filter(valid).unwrap_or_else(|| {
            let book = books
                .iter()
                .find(|b| b.osis == "John" && b.has_text)
                .or_else(|| books.iter().find(|b| b.has_text))
                .or_else(|| books.first());
            match book {
                Some(b) => Place::chapter(&b.osis, 1),
                None => Place::chapter("John", 1),
            }
        });
        let parallel = state.parallel && modules.len() >= 2;
        Ok(ReadingState {
            modules,
            compared,
            parallel,
            place: Some(place),
            view: state.view,
            differences: state.differences,
        })
    }
}
