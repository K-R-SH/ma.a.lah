//! The Tauri shell. It turns calls from the UI into calls to `step-core` and nothing else:
//! there is no rule in this crate that the core does not already enforce.

use std::path::PathBuf;
use std::sync::Arc;

use step_core::{
    library::InstallProgress, AppInfo, Dirs, Error, InstallStatus, ModuleSummary, Settings,
    StepCore,
};
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

pub struct AppState {
    pub core: Arc<StepCore>,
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
            let _ = app.emit("install-progress", &p);
        });
        let _ = app.emit("install-done", result.err());
    });
}

/// Register the commands the UI may call.
pub fn register<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        get_settings,
        set_settings,
        list_modules,
        remove_module,
        app_info,
        install_status
    ])
}

pub fn run() {
    register(tauri::Builder::default())
        .setup(|app| {
            let dirs = Dirs {
                data: app.path().app_data_dir()?,
                config: app.path().app_config_dir()?,
                bundled: bundled_dir(app.path().resource_dir().ok()),
            };
            let core = Arc::new(StepCore::open(dirs)?);
            app.manage(AppState { core: core.clone() });
            install_in_background(core, app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the app");
}

#[cfg(test)]
mod tests;
