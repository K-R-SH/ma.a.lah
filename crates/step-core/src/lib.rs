//! `step-core`: what the app does that is not drawing a window.
//!
//! Three things live here for now: the module [`library`] (what is installed, which modules come with
//! the app, what may be removed), reading ([`reading`], the [`view`] tree it builds and
//! [`parallel`] for several versions side by side) and the
//! [`settings`] store. The crate gets its folders from the
//! shell and never asks the operating system itself, and it has no Tauri in its dependency
//! tree (ADR 0001).

pub mod bundled;
pub mod error;
pub mod import;
pub mod library;
pub mod parallel;
pub mod reading;
pub mod reading_state;
pub mod settings;
pub mod study;
pub mod view;

pub use error::{Error, ErrorCode, Result};
pub use import::{ImportProgress, ImportReport, ImportStage, Limits, SkipReason, Skipped};
pub use library::{
    InstallProgress, InstallStatus, Library, ModuleKind, ModuleSummary, RemoveBlock,
};
pub use parallel::{Cell, ParallelChapter, ParallelPane, ParallelRow};
pub use reading::{BookInfo, BookTestament, Chapter, Direction, Place, MAX_VERSIONS};
pub use reading_state::{ReadingState, ReadingStore};
pub use settings::{Settings, SettingsStore, Theme};
pub use study::{
    LexiconEntry, MorphPart, MorphRow, MorphRun, Morphology, Piece, StrongsLanguage, StrongsNumber,
};
pub use view::{Block, Inline, Line, Mark};

use std::path::PathBuf;
use std::sync::Arc;

/// Folders the shell hands to the core.
#[derive(Debug, Clone)]
pub struct Dirs {
    /// Modules (and later indexes) live under here. The library is `<data>/modules`.
    pub data: PathBuf,
    /// `settings.json` lives here.
    pub config: PathBuf,
    /// The folder shipped with the app that holds `bundled.json` and the included modules.
    /// `None` when the build ships none (tests, a development run).
    pub bundled: Option<PathBuf>,
}

/// The core, opened on its folders.
pub struct StepCore {
    pub settings: Arc<SettingsStore>,
    pub reading: ReadingStore,
    pub library: Library,
}

impl StepCore {
    /// Open the settings and the library. Does not install anything: call
    /// [`Library::install_bundled`] for that, so the shell can run it off the UI thread.
    pub fn open(dirs: Dirs) -> Result<StepCore> {
        let settings = Arc::new(SettingsStore::open(&dirs.config)?);
        let reading = ReadingStore::open(&dirs.config)?;
        let library = Library::new(dirs.data.join("modules"), dirs.bundled, settings.clone());
        Ok(StepCore {
            settings,
            reading,
            library,
        })
    }

    /// The remembered reading state, made usable against what is installed now.
    pub fn reading_state(&self) -> Result<ReadingState> {
        self.library.resolve_reading_state(self.reading.get())
    }

    /// Remember the reading state. Returns it as it will be used.
    pub fn set_reading_state(&self, state: ReadingState) -> Result<ReadingState> {
        let state = self.library.resolve_reading_state(state)?;
        self.reading.set(state.clone())?;
        Ok(state)
    }
}

/// What the About line and the Library screen need to know about the running app.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    /// Where the modules are kept, so the Library screen can say.
    pub library_path: String,
}

/// Write the TypeScript for every type that crosses to the UI into `dir`, one file per type.
/// The files are checked in under `app/src/ipc/generated`; a test fails when they are stale.
pub fn export_types(dir: &std::path::Path) -> std::result::Result<(), ts_rs::ExportError> {
    use ts_rs::TS;
    let cfg = ts_rs::Config::new().with_out_dir(dir);
    AppInfo::export_all(&cfg)?;
    Settings::export_all(&cfg)?;
    ModuleSummary::export_all(&cfg)?;
    library::InstallStatus::export_all(&cfg)?;
    import::ImportReport::export_all(&cfg)?;
    import::ImportProgress::export_all(&cfg)?;
    reading::Place::export_all(&cfg)?;
    reading::BookInfo::export_all(&cfg)?;
    reading::Chapter::export_all(&cfg)?;
    parallel::ParallelChapter::export_all(&cfg)?;
    reading_state::ReadingState::export_all(&cfg)?;
    study::LexiconEntry::export_all(&cfg)?;
    study::Morphology::export_all(&cfg)?;
    Error::export_all(&cfg)?;
    Ok(())
}
