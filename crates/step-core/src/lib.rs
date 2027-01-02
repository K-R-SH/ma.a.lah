//! `step-core`: what the app does that is not drawing a window.
//!
//! Three things live here for now: the module [`library`] (what is installed, which modules come with
//! the app, what may be removed), reading ([`reading`], the [`view`] tree it builds and
//! [`parallel`] for several versions side by side) and the
//! [`settings`] store. [`repository`] lists what can be downloaded, and is the only part that uses
//! the network. The crate gets its folders from the
//! shell and never asks the operating system itself, and it has no Tauri in its dependency
//! tree (ADR 0001).

pub mod bundled;
mod cleanup;
mod compare;
mod count;
pub mod error;
pub mod import;
pub mod interlinear;
pub mod library;
pub mod parallel;
pub mod reading;
pub mod reading_state;
mod replace;
pub mod repository;
pub mod search;
pub mod settings;
pub mod study;
mod sync;
pub mod userdata;
pub mod view;

pub use error::{Error, ErrorCode, Result};
pub use import::{ImportProgress, ImportReport, ImportStage, Limits, SkipReason, Skipped};
pub use interlinear::{
    InterlinearChapter, InterlinearColumn, InterlinearPane, InterlinearVerse, Lexicons,
};
pub use library::{
    Change, InstallProgress, InstallStatus, Library, ModuleKind, ModuleSummary, RemoveBlock,
};
pub use parallel::{Cell, ParallelChapter, ParallelPane, ParallelRow};
pub use reading::{BookInfo, BookTestament, Chapter, Direction, Place, MAX_VERSIONS};
pub use reading_state::{ReadingState, ReadingStore, ReadingView};
pub use repository::{
    Catalog, CatalogEntry, CatalogState, DownloadProgress, Fetch, HttpFetch, Repositories,
    Repository, RepositoryList,
};
pub use search::{
    BibleHeadings, BuildingBible, CountScope, Hit, HitText, IndexEvent, IndexState, IndexStatus,
    Marked, Match, Progress, Scope, Search, SearchMode, SearchQuery, SearchResults, SearchState,
    SkippedBible, SortOrder, StrongsCount, StrongsMatch, SubjectEntry, SubjectHeading,
    SubjectResults, SubjectTopic, VerseWord, VerseWords,
};
pub use settings::{InterlinearLine, Settings, SettingsStore, Theme};
pub use study::{
    Gender, Grammar, GrammarMark, GrammarStyle, GrammaticalNumber, GreekMood, GreekTense,
    HebrewForm, LexiconEntry, LexiconSource, LineShape, Matched, MorphPart, MorphRow, MorphRun,
    Morphology, Piece, RelatedWord, Run, Sense, StemGroup, StrongsLanguage, StrongsNumber, Tint,
    Voice, Weight, WordDetail, WordForm, WordGroup, WordGroupKind, WordLanguage, WordRow,
    WordSuggestions, STEP_LEXICON,
};
pub use userdata::{
    HighlightColour, HighlightMark, ImportCounts, Item, ItemFilter, ItemKind, ItemRef, UserData,
    VerseMarks,
};
pub use view::{Block, Inline, Line, Mark};

use std::path::PathBuf;
use std::sync::Arc;

/// Folders the shell hands to the core.
#[derive(Debug, Clone)]
pub struct Dirs {
    /// Modules and search indexes live under here: `<data>/modules` and `<data>/indexes`.
    pub data: PathBuf,
    /// `settings.json` lives here.
    pub config: PathBuf,
    /// The folder shipped with the app that holds `bundled.json` and the included modules.
    /// `None` when the build ships none (tests, a development run).
    pub bundled: Option<PathBuf>,
}

/// The core, opened on its folders.
pub struct StepCore {
    pub userdata: UserData,
    pub settings: Arc<SettingsStore>,
    pub reading: ReadingStore,
    pub library: Library,
    pub search: Arc<Search>,
    pub repositories: Arc<Repositories>,
}

impl StepCore {
    /// Open the settings and the library. Does not install anything: call
    /// [`Library::install_bundled`] for that, so the shell can run it off the UI thread.
    pub fn open(dirs: Dirs) -> Result<StepCore> {
        StepCore::open_with(dirs, Arc::new(HttpFetch::new()))
    }

    /// [`StepCore::open`] with the network replaced, for tests.
    #[doc(hidden)]
    pub fn open_with(dirs: Dirs, fetch: Arc<dyn Fetch>) -> Result<StepCore> {
        let settings = Arc::new(SettingsStore::open(&dirs.config)?);
        let reading = ReadingStore::open(&dirs.config)?;
        let library = Library::new(dirs.data.join("modules"), dirs.bundled, settings.clone());
        // The indexes follow the library: each install, import and removal brings them in line.
        let search = Arc::new(Search::new(
            dirs.data.join("modules"),
            dirs.data.join("indexes"),
        ));
        let repositories = Arc::new(Repositories::open(&dirs.config, &dirs.data, fetch)?);
        let follow = search.clone();
        let origins = repositories.clone();
        let kept = settings.clone();
        library.on_change(move |change| match change {
            Change::Removing(module) => follow.cancel(module),
            Change::Removed(module) => {
                origins.forget_origin(module);
                // a settings file that cannot be written is reported where settings are saved
                drop(kept.forget_word_forms(module));
            }
            // a library that cannot be read is reported where it is read
            Change::Done => drop(follow.sync()),
        });
        let userdata = UserData::open(&dirs.data);
        Ok(StepCore {
            userdata,
            settings,
            reading,
            library,
            search,
            repositories,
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
    interlinear::InterlinearChapter::export_all(&cfg)?;
    reading_state::ReadingState::export_all(&cfg)?;
    study::LexiconEntry::export_all(&cfg)?;
    study::LexiconSource::export_all(&cfg)?;
    study::StrongsLanguage::export_all(&cfg)?;
    study::Morphology::export_all(&cfg)?;
    study::WordLanguage::export_all(&cfg)?;
    study::WordSuggestions::export_all(&cfg)?;
    study::WordDetail::export_all(&cfg)?;
    study::CrossReferences::export_all(&cfg)?;
    study::PassageText::export_all(&cfg)?;
    search::SearchQuery::export_all(&cfg)?;
    search::SearchResults::export_all(&cfg)?;
    search::VerseWords::export_all(&cfg)?;
    search::SubjectResults::export_all(&cfg)?;
    search::IndexStatus::export_all(&cfg)?;
    search::StrongsCount::export_all(&cfg)?;
    search::IndexEvent::export_all(&cfg)?;
    RepositoryList::export_all(&cfg)?;
    Catalog::export_all(&cfg)?;
    DownloadProgress::export_all(&cfg)?;
    userdata::Item::export_all(&cfg)?;
    userdata::ItemFilter::export_all(&cfg)?;
    userdata::VerseMarks::export_all(&cfg)?;
    userdata::ImportCounts::export_all(&cfg)?;
    Error::export_all(&cfg)?;
    export_book_names(dir)?;
    Ok(())
}

/// The full English name of every book, for the app to name a book that the open version does
/// not list.
fn export_book_names(dir: &std::path::Path) -> std::io::Result<()> {
    let mut out = String::from("// Generated from jsword-rs. Do not edit this file manually.\n\n");
    out.push_str("export const BOOK_NAMES: Record<string, string> = {\n");
    for (osis, _) in jsword_rs::books::BOOKS {
        out.extend([format!(
            "  {osis:?}: {:?},\n",
            jsword_rs::books::preferred_name(osis)
        )]);
    }
    out.push_str("};\n");
    std::fs::write(dir.join("BookNames.ts"), out)
}
