//! The Tauri shell. It turns calls from the UI into calls to `step-core` and nothing else:
//! there is no rule in this crate that the core does not already enforce.

#![expect(
    clippy::needless_pass_by_value,
    reason = "a Tauri command takes its state by value"
)]
#![expect(
    clippy::unreachable,
    reason = "Tauri's command macro writes one into every async command"
)]

use std::path::PathBuf;
use std::sync::Arc;

use serde::Deserialize;
use step_core::{
    library::InstallProgress,
    study::{CrossReferences, PassageText},
    AppInfo, BookInfo, Catalog, Chapter, Dirs, DownloadProgress, Error, ErrorCode, ImportCounts,
    ImportProgress, ImportReport, IndexEvent, IndexStatus, InstallStatus, InterlinearChapter, Item,
    ItemFilter, LexiconEntry, LexiconSource, Lexicons, ModuleSummary, Morphology, ParallelChapter,
    Place, ReadingState, Repository, RepositoryList, Scope, SearchQuery, SearchResults, Settings,
    StepCore, StrongsCount, StrongsLanguage, SubjectResults, VerseMarks, VerseWords, WordDetail,
    WordLanguage, WordSuggestions,
};
use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use tauri_plugin_dialog::DialogExt;

pub struct AppState {
    pub core: Arc<StepCore>,
    pub host: Arc<dyn Host>,
}

/// What the user wants to import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Zip,
    Folder,
}

/// What an import needs from the window system: a way for the user to choose, and a way to tell
/// the window how far it got. The real host opens the system dialog from Rust, so the window
/// never names a path itself and needs no permission for dialogs or files.
pub trait Host: Send + Sync {
    /// The chosen path, or `None` when the user cancelled.
    fn pick(&self, kind: SourceKind) -> Option<PathBuf>;
    fn import_progress(&self, progress: &ImportProgress);
    fn download_progress(&self, progress: &DownloadProgress);
    /// The file to export notes to, or to import them from. `None` when the user cancelled.
    fn pick_backup(&self, save: bool) -> Option<PathBuf>;
}

struct TauriHost<R: Runtime>(AppHandle<R>);

impl<R: Runtime> Host for TauriHost<R> {
    fn import_progress(&self, progress: &ImportProgress) {
        drop(self.0.emit("import-progress", progress)); // no window left to tell
    }

    fn download_progress(&self, progress: &DownloadProgress) {
        drop(self.0.emit("download-progress", progress)); // no window left to tell
    }

    fn pick(&self, kind: SourceKind) -> Option<PathBuf> {
        let dialog = self.0.dialog().file();
        let chosen = match kind {
            SourceKind::Zip => dialog
                .set_title("Choose a module zip file")
                .add_filter("Zip file", &["zip"])
                .blocking_pick_file(),
            SourceKind::Folder => dialog
                .set_title("Choose a folder with modules")
                .blocking_pick_folder(),
        };
        chosen.and_then(|p| p.into_path().ok())
    }

    fn pick_backup(&self, save: bool) -> Option<PathBuf> {
        let dialog = self.0.dialog().file().add_filter("Notes backup", &["json"]);
        let chosen = if save {
            dialog
                .set_title("Export your notes and bookmarks")
                .set_file_name("maalah-notes.json")
                .blocking_save_file()
        } else {
            dialog
                .set_title("Choose a backup to import")
                .blocking_pick_file()
        };
        chosen.and_then(|p| p.into_path().ok())
    }
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    state.core.settings.get()
}

#[tauri::command]
async fn set_settings(state: State<'_, AppState>, settings: Settings) -> Result<Settings, Error> {
    state.core.settings.set(settings)
}

#[tauri::command]
async fn list_modules(state: State<'_, AppState>) -> Result<Vec<ModuleSummary>, Error> {
    state.core.library.list()
}

#[tauri::command]
async fn remove_module(state: State<'_, AppState>, id: String) -> Result<(), Error> {
    state.core.library.remove(&id)
}

/// Let the user choose a zip file or a folder, and import the modules in it. Runs on a thread of
/// its own and sends `import-progress` events. Returns `None` when the user cancelled.
#[tauri::command]
async fn import_modules(
    state: State<'_, AppState>,
    kind: SourceKind,
) -> Result<Option<ImportReport>, Error> {
    let core = state.core.clone();
    let host = state.host.clone();
    tauri::async_runtime::spawn_blocking(move || pick_and_import(&core, host.as_ref(), kind))
        .await
        .map_err(|e| {
            Error::new(
                ErrorCode::Io,
                format!("The import stopped unexpectedly: {e}"),
            )
        })?
}

fn pick_and_import(
    core: &StepCore,
    host: &dyn Host,
    kind: SourceKind,
) -> Result<Option<ImportReport>, Error> {
    match host.pick(kind) {
        Some(path) => core
            .library
            .import(&path, |p| host.import_progress(&p))
            .map(Some),
        None => Ok(None),
    }
}

#[tauri::command]
async fn list_repositories(state: State<'_, AppState>) -> Result<RepositoryList, Error> {
    Ok(state.core.repositories.list())
}

/// The user has read the notice: requests may be sent from now on.
#[tauri::command]
async fn accept_network_notice(state: State<'_, AppState>) -> Result<(), Error> {
    state.core.repositories.accept_notice()
}

#[tauri::command]
async fn add_repository(
    state: State<'_, AppState>,
    name: String,
    catalog_url: String,
    package_url: String,
) -> Result<Repository, Error> {
    state
        .core
        .repositories
        .add(&name, &catalog_url, &package_url)
}

#[tauri::command]
async fn set_repository_enabled(
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<(), Error> {
    state.core.repositories.set_enabled(&id, enabled)
}

#[tauri::command]
async fn remove_repository(state: State<'_, AppState>, id: String) -> Result<(), Error> {
    state.core.repositories.remove(&id)
}

/// What a repository offers. Uses its saved list unless `refresh` is set or there is none.
#[tauri::command]
async fn get_catalog(
    state: State<'_, AppState>,
    repository: String,
    refresh: bool,
) -> Result<Catalog, Error> {
    let core = state.core.clone();
    blocking(move || {
        core.repositories
            .catalog(&core.library, &repository, refresh)
    })
    .await
}

/// What a repository offered when last asked. Sends nothing.
#[tauri::command]
async fn get_saved_catalog(
    state: State<'_, AppState>,
    repository: String,
) -> Result<Option<Catalog>, Error> {
    let core = state.core.clone();
    blocking(move || core.repositories.saved_catalog(&core.library, &repository)).await
}

/// Install or update a module from a repository, with `download-progress` events.
#[tauri::command]
async fn download_module(
    state: State<'_, AppState>,
    repository: String,
    id: String,
) -> Result<(), Error> {
    let core = state.core.clone();
    let host = state.host.clone();
    blocking(move || {
        core.repositories
            .download(&core.library, &repository, &id, |p| {
                host.download_progress(&p);
            })
    })
    .await
}

#[tauri::command]
fn cancel_download(state: State<'_, AppState>) {
    state.core.repositories.cancel_download();
}

/// Run work that reads the network or many files off the threads that answer the window.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, Error> + Send + 'static,
) -> Result<T, Error> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| Error::new(ErrorCode::Io, format!("The work stopped unexpectedly: {e}")))?
}

/// The books of a version, in its own order, for the pickers.
#[tauri::command]
async fn list_books(state: State<'_, AppState>, module: String) -> Result<Vec<BookInfo>, Error> {
    state.core.library.books(&module)
}

/// One chapter of a version, ready to draw.
#[tauri::command]
async fn get_chapter(
    state: State<'_, AppState>,
    module: String,
    book: String,
    chapter: u32,
) -> Result<Chapter, Error> {
    state.core.library.chapter(&module, &book, chapter)
}

/// One chapter in one to six versions, verses level across them. The place is in the numbering
/// of the first version.
#[tauri::command]
async fn get_parallel(
    state: State<'_, AppState>,
    modules: Vec<String>,
    book: String,
    chapter: u32,
    differences: Option<bool>,
) -> Result<ParallelChapter, Error> {
    state
        .core
        .library
        .parallel(&modules, &book, chapter, differences.unwrap_or(false))
}

/// One chapter word by word: the first version in columns, the others under its words.
#[tauri::command]
async fn get_interlinear(
    state: State<'_, AppState>,
    modules: Vec<String>,
    book: String,
    chapter: u32,
    lexicons: Lexicons,
) -> Result<InterlinearChapter, Error> {
    state
        .core
        .library
        .interlinear(&modules, &book, chapter, &lexicons)
}

/// Turn what the user typed (`Jn 3:16`) into a place of this version.
#[tauri::command]
async fn resolve_reference(
    state: State<'_, AppState>,
    module: String,
    text: String,
) -> Result<Place, Error> {
    state.core.library.resolve_reference(&module, &text)
}

/// Carry a place over to another version, through the verse mapping.
#[tauri::command]
async fn convert_place(
    state: State<'_, AppState>,
    from: String,
    to: String,
    place: Place,
) -> Result<Place, Error> {
    state.core.library.convert_place(&from, &to, &place)
}

/// A place in the KJV's numbering, as a lexicon names verses, in a version's own.
#[tauri::command]
async fn place_from_kjv(
    state: State<'_, AppState>,
    module: String,
    place: Place,
) -> Result<Place, Error> {
    state.core.library.place_from_kjv(&module, &place)
}

/// The lexicon entry of a Strong's number (`G509`). `source` is `step` or a lexicon module's id;
/// without it the installed lexicon of the number's language is read.
#[tauri::command]
async fn get_lexicon_entry(
    state: State<'_, AppState>,
    strongs: String,
    source: Option<String>,
) -> Result<LexiconEntry, Error> {
    state
        .core
        .library
        .get_lexicon_entry(&strongs, source.as_deref())
}

/// The lexicons the word panel offers for Greek or Hebrew.
#[tauri::command]
async fn list_lexicons(
    state: State<'_, AppState>,
    language: StrongsLanguage,
) -> Result<Vec<LexiconSource>, Error> {
    state.core.library.list_lexicons(language)
}

/// Expand morphology codes into labelled rows. A code that cannot be expanded is a value, not an
/// error.
#[tauri::command]
async fn expand_morphology(
    state: State<'_, AppState>,
    codes: Vec<String>,
) -> Result<Vec<Morphology>, Error> {
    Ok(state.core.library.expand_morphology(&codes))
}

/// One page of a search. Never waits for an index: it says `building` and how far.
#[tauri::command]
async fn search(
    state: State<'_, AppState>,
    query: SearchQuery,
    offset: u32,
    limit: u32,
) -> Result<SearchResults, Error> {
    let core = &state.core;
    core.search.search(&core.library, &query, offset, limit)
}

/// The topics and headings that hold the typed words. Never waits for an index.
#[tauri::command]
async fn search_subjects(
    state: State<'_, AppState>,
    modules: Vec<String>,
    text: String,
    scope: Scope,
) -> Result<SubjectResults, Error> {
    let core = &state.core;
    core.search
        .search_subjects(&core.library, &modules, &text, &scope)
}

/// One page of the verses of a subheading.
#[tauri::command]
async fn get_subject_verses(
    state: State<'_, AppState>,
    modules: Vec<String>,
    id: u32,
    scope: Scope,
    offset: u32,
    limit: u32,
) -> Result<SearchResults, Error> {
    let core = &state.core;
    core.search
        .subject_verses(&core.library, &modules, id, &scope, offset, limit)
}

/// How a typed search range reads (`mt 5-7` is `Matthew 5-7`).
#[tauri::command]
async fn read_search_range(
    state: State<'_, AppState>,
    module: String,
    text: String,
) -> Result<String, Error> {
    let core = &state.core;
    core.search.read_scope(&core.library, &module, &text)
}

#[tauri::command]
async fn index_status(state: State<'_, AppState>, module: String) -> Result<IndexStatus, Error> {
    state.core.search.index_status(&module)
}

/// Queue a build of a Bible's index, ahead of the others, if it has none.
#[tauri::command]
async fn ensure_index(state: State<'_, AppState>, module: String) -> Result<(), Error> {
    state.core.search.ensure_index(&module, true)
}

/// The words of a verse, with how often each is in the book and the Bible.
#[tauri::command]
async fn get_verse_words(
    state: State<'_, AppState>,
    module: String,
    place: Place,
) -> Result<VerseWords, Error> {
    let core = &state.core;
    core.search.verse_words(&core.library, &module, &place)
}

/// What two verses have to share to be related.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum RelatedBy {
    Meaning,
    Vocabulary,
}

/// The verses related to a verse: by the list of meanings, or by its less common words.
#[tauri::command]
async fn get_related_verses(
    state: State<'_, AppState>,
    module: String,
    place: Place,
    by: RelatedBy,
) -> Result<SearchResults, Error> {
    let core = &state.core;
    match by {
        RelatedBy::Meaning => core
            .search
            .related_by_meaning(&core.library, &module, &place),
        RelatedBy::Vocabulary => core
            .search
            .related_by_vocabulary(&core.library, &module, &place),
    }
}

/// In how many verses of a Bible a Strong's number stands.
#[tauri::command]
async fn count_strongs(
    state: State<'_, AppState>,
    module: String,
    number: String,
) -> Result<StrongsCount, Error> {
    let core = &state.core;
    core.search.count_strongs(&core.library, &module, &number)
}

/// The word a Word search is of, with the verses of each of its forms.
#[tauri::command]
async fn get_word(
    state: State<'_, AppState>,
    number: String,
    gloss: Option<String>,
    module: String,
) -> Result<Option<WordDetail>, Error> {
    let core = &state.core;
    core.search
        .word(&core.library, &number, gloss.as_deref(), &module)
}

/// The words the Word search offers for what has been typed.
#[tauri::command]
async fn suggest_words(
    state: State<'_, AppState>,
    text: String,
    language: WordLanguage,
    module: String,
    limit: u32,
) -> Result<WordSuggestions, Error> {
    let core = &state.core;
    core.search
        .suggest_words(&core.library, &text, language, &module, limit)
}

#[tauri::command]
async fn get_reading_state(state: State<'_, AppState>) -> Result<ReadingState, Error> {
    state.core.reading_state()
}

#[tauri::command]
async fn set_reading_state(
    state: State<'_, AppState>,
    reading: ReadingState,
) -> Result<ReadingState, Error> {
    state.core.set_reading_state(reading)
}

/// The passage tables' rows and TSK's entry for a verse.
#[tauri::command]
async fn cross_references(
    state: State<'_, AppState>,
    module: String,
    book: String,
    chapter: u32,
    verse: u32,
) -> Result<CrossReferences, Error> {
    state
        .core
        .library
        .cross_references(&module, &book, chapter, verse)
}

/// The words of a referenced passage, for its preview.
#[tauri::command]
async fn passage_text(
    state: State<'_, AppState>,
    module: String,
    target: String,
) -> Result<PassageText, Error> {
    state.core.library.passage_text(&module, &target)
}

/// The notes, bookmarks and highlights on the verses of a chapter.
#[tauri::command]
async fn chapter_marks(
    state: State<'_, AppState>,
    module: String,
    book: String,
    chapter: u32,
) -> Result<Vec<VerseMarks>, Error> {
    let core = &state.core;
    core.userdata
        .chapter_marks(&core.library, &module, &book, chapter)
}

#[tauri::command]
async fn list_items(state: State<'_, AppState>, filter: ItemFilter) -> Result<Vec<Item>, Error> {
    state.core.userdata.list(&filter)
}

#[tauri::command]
async fn get_item(state: State<'_, AppState>, id: String) -> Result<Item, Error> {
    state.core.userdata.get(&id)
}

#[tauri::command]
async fn save_item(state: State<'_, AppState>, item: Item) -> Result<Item, Error> {
    let core = &state.core;
    core.userdata.save(&core.library, item)
}

/// Returns the deleted item: saving it again undoes the deletion.
#[tauri::command]
async fn delete_item(state: State<'_, AppState>, id: String) -> Result<Item, Error> {
    state.core.userdata.delete(&id)
}

/// Let the user choose a file and write every item to it. `None` when they cancelled.
#[tauri::command]
async fn export_items(state: State<'_, AppState>) -> Result<Option<u32>, Error> {
    let core = state.core.clone();
    let host = state.host.clone();
    with_backup(host, true, move |path| core.userdata.export(&path)).await
}

/// Let the user choose a backup and merge it in. `None` when they cancelled.
#[tauri::command]
async fn import_items(state: State<'_, AppState>) -> Result<Option<ImportCounts>, Error> {
    let core = state.core.clone();
    let host = state.host.clone();
    with_backup(host, false, move |path| core.userdata.import(&path)).await
}

/// The dialog blocks, so it gets a thread of its own.
async fn with_backup<T: Send + 'static>(
    host: Arc<dyn Host>,
    save: bool,
    work: impl FnOnce(PathBuf) -> Result<T, Error> + Send + 'static,
) -> Result<Option<T>, Error> {
    tauri::async_runtime::spawn_blocking(move || host.pick_backup(save).map(work).transpose())
        .await
        .map_err(|e| Error::new(ErrorCode::Io, format!("It stopped unexpectedly: {e}")))?
}

/// The places visited, newest first, in the numbering of `module`.
#[tauri::command]
async fn recent_places(state: State<'_, AppState>, module: String) -> Result<Vec<Place>, Error> {
    let core = &state.core;
    core.userdata.recent_places(&core.library, &module)
}

#[tauri::command]
async fn record_place(
    state: State<'_, AppState>,
    module: String,
    place: Place,
) -> Result<(), Error> {
    let core = &state.core;
    core.userdata.record_place(&core.library, &module, &place)
}

/// Something to tell the user about their data, such as a damaged file that was put aside.
#[tauri::command]
fn user_data_notice(state: State<'_, AppState>) -> Option<String> {
    state.core.userdata.notice()
}

#[tauri::command]
fn app_info(state: State<'_, AppState>) -> AppInfo {
    AppInfo {
        name: "ma.a.lah".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        library_path: state.core.library.root().display().to_string(),
    }
}

#[tauri::command]
fn install_status(state: State<'_, AppState>) -> InstallStatus {
    state.core.library.install_status()
}

/// The folder the installer carries the included modules in, if this build has any.
fn bundled_dir(resource_dir: Option<PathBuf>) -> Option<PathBuf> {
    resource_dir
        .map(|d| d.join("bundled"))
        .filter(|d| d.join(step_core::bundled::MANIFEST_FILE).exists())
}

/// Install the included modules on a thread of their own, and tell the window how it goes.
/// A window that opens late asks `install_status` instead.
pub fn install_in_background<R: Runtime>(core: Arc<StepCore>, app: AppHandle<R>) {
    std::thread::spawn(move || {
        let result = core.library.install_bundled(|p: InstallProgress| {
            drop(app.emit("install-progress", &p));
        });
        drop(app.emit("install-done", result.err()));
    });
}

/// Tell the window how the builds of the search indexes go: `index-progress` while one runs and
/// `index-done` when it ends, with the error if it failed.
pub fn follow_indexes<R: Runtime>(core: &StepCore, app: AppHandle<R>) {
    core.search.on_event(move |event| {
        let name = match event {
            IndexEvent::Progress { .. } => "index-progress",
            IndexEvent::Done { .. } => "index-done",
        };
        drop(app.emit(name, &event));
    });
}

/// Register the commands the UI may call.
pub fn register<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        get_settings,
        set_settings,
        list_modules,
        remove_module,
        import_modules,
        app_info,
        install_status,
        list_books,
        get_chapter,
        get_parallel,
        get_interlinear,
        resolve_reference,
        convert_place,
        place_from_kjv,
        get_lexicon_entry,
        list_lexicons,
        expand_morphology,
        get_reading_state,
        set_reading_state,
        search,
        search_subjects,
        get_subject_verses,
        read_search_range,
        index_status,
        ensure_index,
        count_strongs,
        suggest_words,
        get_word,
        get_verse_words,
        get_related_verses,
        list_repositories,
        accept_network_notice,
        add_repository,
        set_repository_enabled,
        remove_repository,
        get_catalog,
        get_saved_catalog,
        download_module,
        cancel_download,
        cross_references,
        passage_text,
        chapter_marks,
        list_items,
        get_item,
        save_item,
        delete_item,
        export_items,
        import_items,
        recent_places,
        record_place,
        user_data_notice
    ])
}

/// Start the app.
///
/// # Panics
///
/// When Tauri cannot start: there is no window to show the error in.
#[expect(
    clippy::expect_used,
    reason = "without the app there is nothing to run, and nowhere to show the error"
)]
pub fn run() {
    register(tauri::Builder::default())
        .plugin(tauri_plugin_dialog::init())
        // The window opens outside links itself (see ExternalLink), so the plugin's own click
        // handler is left out.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .setup(|app| {
            let dirs = Dirs {
                data: app.path().app_data_dir()?,
                config: app.path().app_config_dir()?,
                bundled: bundled_dir(app.path().resource_dir().ok()),
            };
            let core = Arc::new(StepCore::open(dirs)?);
            app.manage(AppState {
                core: core.clone(),
                host: Arc::new(TauriHost(app.handle().clone())),
            });
            follow_indexes(&core, app.handle().clone());
            install_in_background(core, app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the app");
}

#[cfg(test)]
mod tests;
