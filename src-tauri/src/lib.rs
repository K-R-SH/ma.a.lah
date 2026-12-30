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
    library::InstallProgress, AppInfo, BookInfo, Catalog, Chapter, Dirs, DownloadProgress, Error,
    ErrorCode, ImportProgress, ImportReport, IndexEvent, IndexStatus, InstallStatus, LexiconEntry,
    ModuleSummary, Morphology, ParallelChapter, Place, ReadingState, Repository, RepositoryList,
    SearchQuery, SearchResults, Settings, StepCore, StrongsCount,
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

/// The lexicon entry of a Strong's number (`G509`), from the installed lexicon of its language.
#[tauri::command]
async fn get_lexicon_entry(
    state: State<'_, AppState>,
    strongs: String,
) -> Result<LexiconEntry, Error> {
    state.core.library.get_lexicon_entry(&strongs)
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
        resolve_reference,
        convert_place,
        get_lexicon_entry,
        expand_morphology,
        get_reading_state,
        set_reading_state,
        search,
        read_search_range,
        index_status,
        ensure_index,
        count_strongs,
        list_repositories,
        accept_network_notice,
        add_repository,
        set_repository_enabled,
        remove_repository,
        get_catalog,
        get_saved_catalog,
        download_module,
        cancel_download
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
