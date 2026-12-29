//! The module library: what is installed, what comes with the app, what may be removed.

use crate::cleanup;
use crate::count::count;
use crate::sync::Locked;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use jsword_rs::conf::BookType;
use jsword_rs::module::{discover, ModuleInfo};
use jsword_rs::storage::FsStorage;
use jsword_rs::sword::{unreadable, Unreadable};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::bundled::{self, Folder, Manifest, ModuleFiles, REQUIRED_IDS};
use crate::error::{Error, ErrorCode, Result};
use crate::import::{self, ImportProgress, ImportReport, Limits};
use crate::reading::Handle;
use crate::replace;
use crate::repository::version;
use crate::settings::SettingsStore;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ModuleKind {
    Bible,
    Lexicon,
    Commentary,
    Other,
}

/// Why a module cannot be removed. The code is stable and the message is shown as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct RemoveBlock {
    pub code: ErrorCode,
    pub message: String,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a separate fact the UI shows"
)]
/// One row of the Library screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModuleSummary {
    pub id: String,
    pub description: String,
    pub kind: ModuleKind,
    pub language: String,
    /// The module's `DistributionLicense` line, if it has one.
    pub licence: Option<String>,
    #[ts(type = "number")]
    pub size_bytes: u64,
    /// Comes with the app.
    pub included: bool,
    /// The app cannot work without it.
    pub required: bool,
    /// The module declares a cipher key and none was given, so it cannot be read yet.
    pub needs_key: bool,
    /// A Bible in a language whose other word forms can be searched.
    pub stemmable: bool,
    pub can_remove: bool,
    /// Set exactly when `canRemove` is false.
    pub remove_block: Option<RemoveBlock>,
}

/// Progress of the first-start installation, for the shell to turn into an event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InstallProgress {
    pub module: String,
    /// 1-based position of this module among those being installed.
    pub index: u32,
    pub total: u32,
}

/// Where the first-start installation stands, so a window that opens late can still show it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InstallStatus {
    pub running: bool,
    pub progress: Option<InstallProgress>,
    /// Why the last installation failed, if it did.
    pub error: Option<Error>,
}

/// What [`Library::on_change`] is told.
#[derive(Debug, Clone, Copy)]
pub enum Change<'a> {
    /// This module's files are about to be deleted.
    Removing(&'a str),
    /// The user removed this module. An update is not a removal, though it sends `Removing`.
    Removed(&'a str),
    /// The installed modules may have changed.
    Done,
}

type Listener = Box<dyn Fn(Change<'_>) + Send + Sync>;

pub struct Library {
    /// `<data>/modules`: holds `mods.d` and `modules`.
    root: PathBuf,
    bundled_dir: Option<PathBuf>,
    settings: Arc<SettingsStore>,
    /// Installing and removing change files; only one of them runs at a time.
    changing: Mutex<()>,
    status: Mutex<InstallStatus>,
    /// Opened modules, by id. Cleared whenever the library changes.
    opened: Mutex<HashMap<String, Arc<Handle>>>,
    /// Told after every operation that may have changed what is installed.
    changed: OnceLock<Listener>,
}

pub(crate) fn kind_of(info: &ModuleInfo) -> ModuleKind {
    match info.book_type() {
        Some(BookType::RawText | BookType::ZText | BookType::ZText4) => ModuleKind::Bible,
        Some(BookType::RawLd | BookType::RawLd4 | BookType::ZLd) => ModuleKind::Lexicon,
        Some(
            BookType::RawCom
            | BookType::RawCom4
            | BookType::ZCom
            | BookType::ZCom4
            | BookType::HrefCom
            | BookType::RawFiles,
        ) => ModuleKind::Commentary,
        _ => ModuleKind::Other,
    }
}

impl Library {
    pub fn new(
        root: PathBuf,
        bundled_dir: Option<PathBuf>,
        settings: Arc<SettingsStore>,
    ) -> Library {
        // An update that was cut short is undone before anything reads the library.
        replace::recover(&root);
        Library {
            root,
            bundled_dir,
            settings,
            changing: Mutex::new(()),
            status: Mutex::new(InstallStatus::default()),
            opened: Mutex::new(HashMap::new()),
            changed: OnceLock::new(),
        }
    }

    /// Be told before a removal, and after each install, import and removal, however it ended.
    /// Set once.
    pub fn on_change(&self, told: impl Fn(Change<'_>) + Send + Sync + 'static) {
        drop(self.changed.set(Box::new(told))); // told once, when the core opens
    }

    fn tell(&self, change: Change<'_>) {
        if let Some(told) = self.changed.get() {
            told(change);
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn cache(&self) -> &Mutex<HashMap<String, Arc<Handle>>> {
        &self.opened
    }

    /// Forget the opened modules, so the next read opens them again.
    fn forget_opened(&self) {
        self.opened.locked().clear();
    }

    pub(crate) fn bundled_manifest(&self) -> Option<Manifest> {
        self.manifest()
    }

    fn manifest(&self) -> Option<Manifest> {
        self.bundled_dir
            .as_deref()
            .and_then(|d| Manifest::read(d).ok())
    }

    pub(crate) fn discover(&self) -> Result<Vec<ModuleInfo>> {
        discover(&FsStorage::new(&self.root))
            .map(jsword_rs::module::supported)
            .map_err(|e| {
                Error::new(
                    ErrorCode::Module,
                    format!("The module library cannot be read: {e}"),
                )
            })
    }

    /// Every supported module in the library, sorted by id.
    pub fn list(&self) -> Result<Vec<ModuleSummary>> {
        let manifest = self.manifest();
        let infos = self.discover()?;
        let bibles = infos
            .iter()
            .filter(|i| kind_of(i) == ModuleKind::Bible)
            .count();
        infos
            .iter()
            .map(|info| {
                let id = info.id().to_owned();
                let kind = kind_of(info);
                let entry = manifest.as_ref().and_then(|m| m.get(&id));
                let required =
                    REQUIRED_IDS.contains(&id.as_str()) || entry.is_some_and(|e| e.required);
                let block = remove_block(kind, required, bibles);
                let files = bundled::module_files(&self.root, &info.conf_path, &info.conf)?;
                let size: u64 = files
                    .all()
                    .iter()
                    .filter_map(|p| std::fs::metadata(self.root.join(p)).ok())
                    .map(|m| m.len())
                    .sum();
                Ok(ModuleSummary {
                    description: info.conf.get("Description").unwrap_or(&id).to_owned(),
                    kind,
                    language: info.conf.get("Lang").unwrap_or("en").to_owned(),
                    licence: info.conf.get("DistributionLicense").map(str::to_owned),
                    size_bytes: size,
                    included: entry.is_some(),
                    required,
                    needs_key: info.needs_key(),
                    stemmable: kind == ModuleKind::Bible
                        && crate::search::stemmer_language(info.conf.get("Lang").unwrap_or("en"))
                            .is_some(),
                    can_remove: block.is_none(),
                    remove_block: block,
                    id,
                })
            })
            .collect()
    }

    /// Remove a module and its files. The rules are enforced here, not in the UI. An included
    /// module that is removed is recorded so it is not installed again at the next start.
    pub fn remove(&self, id: &str) -> Result<()> {
        let _changing = self.changing.locked();
        let _forget = Forget::new(self);
        replace::recover(&self.root);
        let infos = self.discover()?;
        let Some(info) = infos.iter().find(|i| i.id() == id) else {
            return Err(Error::new(
                ErrorCode::ModuleNotFound,
                format!("No module named {id} is installed."),
            ));
        };
        let kind = kind_of(info);
        let manifest = self.manifest();
        let entry = manifest.as_ref().and_then(|m| m.get(id));
        let required = REQUIRED_IDS.contains(&id) || entry.is_some_and(|e| e.required);
        let bibles = infos
            .iter()
            .filter(|i| kind_of(i) == ModuleKind::Bible)
            .count();
        if let Some(b) = remove_block(kind, required, bibles) {
            return Err(Error::new(b.code, b.message));
        }
        let files = self.files_of_only(info, &infos)?;
        // Record first, so a crash half way never brings an included module back.
        if entry.is_some() {
            self.settings.set_removed_bundled(id, true)?;
        }
        self.tell(Change::Removing(id));
        // The conf file goes first: the module is gone from the list as soon as it is deleted.
        remove_file(&self.root.join(&files.conf))?;
        self.tell(Change::Removed(id));
        for p in &files.data {
            remove_file(&self.root.join(p))?;
        }
        for p in &files.data {
            prune_empty_dirs(&self.root, p);
        }
        Ok(())
    }

    /// The files of an installed module that are not another's. A module imported by an earlier
    /// version may have a `DataPath` that takes in other modules; their claim comes first.
    fn files_of_only(&self, info: &ModuleInfo, installed: &[ModuleInfo]) -> Result<ModuleFiles> {
        let mut files = bundled::module_files(&self.root, &info.conf_path, &info.conf)?;
        for other in installed {
            if other.id() == info.id() || Folder::of(&other.conf).is_none() {
                continue;
            }
            let theirs = bundled::module_files(&self.root, &other.conf_path, &other.conf)?;
            files.data.retain(|f| !theirs.data.contains(f));
        }
        Ok(files)
    }

    /// Add the modules found in a folder or a zip file to the library. Modules that are already
    /// installed or that the app cannot read are skipped and reported; the rest are imported. If
    /// the source is not usable, or anything fails on the way, the library is left as it was.
    /// `progress` is called as the work goes on.
    pub fn import(
        &self,
        source: &Path,
        progress: impl FnMut(ImportProgress),
    ) -> Result<ImportReport> {
        self.import_with(source, Limits::default(), progress, |_| Ok(()))
    }

    /// [`Library::import`] with its limits set, for tests.
    #[doc(hidden)]
    pub fn import_for_test(&self, source: &Path, limits: Limits) -> Result<ImportReport> {
        self.import_with(source, limits, |_| {}, |_| Ok(()))
    }

    /// [`Library::import`] with its limits and a hook before each file is moved, for tests.
    pub(crate) fn import_with(
        &self,
        source: &Path,
        limits: Limits,
        mut progress: impl FnMut(ImportProgress),
        mut before_each_file: impl FnMut(usize) -> std::io::Result<()>,
    ) -> Result<ImportReport> {
        let _changing = self.changing.locked();
        let _forget = Forget::new(self);
        let installed = discover(&FsStorage::new(&self.root)).map_err(|e| {
            Error::new(
                ErrorCode::Module,
                format!("The module library cannot be read: {e}"),
            )
        })?;
        import::run(
            &self.root,
            import::Installed::of(&installed),
            source,
            limits,
            &mut progress,
            &mut before_each_file,
        )
    }

    /// Put the module `id` from a downloaded zip into the library, as a new module or in place
    /// of the installed one. The zip must hold that module and no other, and is checked as an
    /// imported one is.
    ///
    /// `go_on` fails once the user has cancelled. It is asked after the wait for the library and
    /// again before anything in it changes.
    pub(crate) fn install_downloaded(
        &self,
        id: &str,
        zip: &Path,
        go_on: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        let _changing = self.changing.locked();
        go_on()?;
        let _forget = Forget::new(self);
        replace::recover(&self.root);
        let staging = self.root.join(".staging");
        cleanup::report("remove a folder", std::fs::remove_dir_all(&staging));
        let result = self.install_staged(id, zip, &staging.join("download"), go_on);
        cleanup::report("remove a folder", std::fs::remove_dir_all(&staging));
        result
    }

    fn install_staged(
        &self,
        id: &str,
        zip: &Path,
        staging: &Path,
        go_on: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        std::fs::create_dir_all(staging).map_err(|e| Error::io("create the staging folder", e))?;
        let mut budget = import::Budget {
            limits: Limits::default(),
            total: 0,
        };
        let roots = import::extract_zip(zip, staging, &mut budget, &mut |_| {})?;
        let mismatch = || {
            Error::new(
                ErrorCode::DownloadMismatch,
                format!("The download does not hold exactly the module {id}."),
            )
        };
        let [root] = roots.as_slice() else {
            return Err(mismatch());
        };
        let found = discover(&FsStorage::new(root)).map_err(|e| {
            Error::new(
                ErrorCode::Module,
                format!("The downloaded module cannot be read: {e}"),
            )
        })?;
        let [new] = found.as_slice() else {
            return Err(mismatch());
        };
        if new.id() != id {
            return Err(mismatch());
        }
        // The list said it could be read; the package itself decides.
        match unreadable(&new.conf) {
            Some(Unreadable::NeedsKey) => {
                return Err(Error::new(
                    ErrorCode::NeedsKey,
                    format!("{id} is locked and needs a key."),
                ))
            }
            Some(Unreadable::Format) => {
                return Err(Error::new(
                    ErrorCode::UnreadableModule,
                    format!("{id} is in a format the app cannot read yet."),
                ))
            }
            None => {}
        }
        let Some(folder) = Folder::of(&new.conf) else {
            return Err(Error::new(
                ErrorCode::DownloadFailed,
                format!(
                    "{id} does not keep its files in a folder of its own, so it was not installed."
                ),
            ));
        };
        let files = bundled::module_files(root, &new.conf_path, &new.conf)?;
        if files.data.is_empty() {
            return Err(mismatch());
        }
        let installed = discover(&FsStorage::new(&self.root)).map_err(|e| {
            Error::new(
                ErrorCode::Module,
                format!("The module library cannot be read: {e}"),
            )
        })?;
        let old = installed.iter().find(|i| i.id().eq_ignore_ascii_case(id));
        let old_files = old.map(|o| self.files_of_only(o, &installed)).transpose()?;
        let overlap = installed
            .iter()
            .filter(|i| !i.id().eq_ignore_ascii_case(id))
            .filter_map(|i| Folder::of(&i.conf))
            .any(|f| f.overlaps(&folder));
        let clash = files.all().into_iter().any(|rel| {
            self.root.join(rel).exists()
                && !old_files.as_ref().is_some_and(|o| o.all().contains(&rel))
        });
        if clash || overlap || old.is_some_and(|o| o.id() != id) {
            return Err(Error::new(
                ErrorCode::DownloadFailed,
                format!("{id} would replace files of another module, so it was not installed."),
            ));
        }
        // The server's package can be older than its list says.
        let version_of =
            |m: &ModuleInfo| m.conf.get("Version").unwrap_or(version::DEFAULT).to_owned();
        if old.is_some_and(|o| version::compare(&version_of(new), &version_of(o)).is_lt()) {
            return Err(Error::new(
                ErrorCode::DownloadFailed,
                format!("The package of {id} is older than the installed version."),
            ));
        }
        go_on()?;
        if let Some(old_files) = old_files {
            self.tell(Change::Removing(id));
            replace::replace(&self.root, id, &old_files, root, &files)
        } else {
            let accepted = import::Accepted {
                id: id.to_owned(),
                files,
            };
            import::commit(
                &self.root,
                &[(root.as_path(), &accepted)],
                &mut |_| {},
                &mut |_| Ok(()),
            )
        }
    }

    /// Install the included modules that are missing and have not been removed by the user.
    /// A module is copied into a staging folder, checked against its checksum, and only then moved
    /// into place with its conf file last, so it is either complete or absent. Returns the ids
    /// installed. `progress` is called before each module.
    pub fn install_bundled(
        &self,
        mut progress: impl FnMut(InstallProgress),
    ) -> Result<Vec<String>> {
        let _changing = self.changing.locked();
        let _forget = Forget::new(self);
        self.set_status(InstallStatus {
            running: true,
            progress: None,
            error: None,
        });
        let result = self.install_bundled_locked(&mut |p| {
            self.set_status(InstallStatus {
                running: true,
                progress: Some(p.clone()),
                error: None,
            });
            progress(p);
        });
        self.set_status(InstallStatus {
            running: false,
            progress: None,
            error: result.as_ref().err().cloned(),
        });
        result
    }

    /// The state of the installation, for a window that opened after it started.
    pub fn install_status(&self) -> InstallStatus {
        self.status.locked().clone()
    }

    fn set_status(&self, status: InstallStatus) {
        *self.status.locked() = status;
    }

    fn install_bundled_locked(
        &self,
        progress: &mut dyn FnMut(InstallProgress),
    ) -> Result<Vec<String>> {
        let Some(dir) = self.bundled_dir.as_deref() else {
            return Ok(Vec::new());
        };
        let manifest = Manifest::read(dir)?;
        let removed = self.settings.removed_bundled();
        let installed: Vec<String> = self.discover()?.iter().map(|i| i.id().to_owned()).collect();
        let todo: Vec<_> = manifest
            .modules
            .iter()
            .filter(|m| !installed.contains(&m.id) && !removed.contains(&m.id))
            .collect();

        let staging = self.root.join(".staging");
        cleanup::report("remove a folder", std::fs::remove_dir_all(&staging));
        let source = FsStorage::new(dir);
        let source_infos = discover(&source).map_err(|e| {
            Error::new(
                ErrorCode::Bundled,
                format!("The bundled modules cannot be read: {e}"),
            )
        })?;

        let mut done = Vec::new();
        let mut first_error = None;
        for (i, m) in todo.iter().enumerate() {
            progress(InstallProgress {
                module: m.id.clone(),
                index: count(i) + 1,
                total: count(todo.len()),
            });
            match self.install_one(dir, &source_infos, m, &staging) {
                Ok(()) => done.push(m.id.clone()),
                Err(e) => {
                    first_error.get_or_insert(e);
                }
            }
        }
        cleanup::report("remove a folder", std::fs::remove_dir_all(&staging));
        match first_error {
            Some(e) => Err(e),
            None => Ok(done),
        }
    }

    fn install_one(
        &self,
        dir: &Path,
        source_infos: &[ModuleInfo],
        m: &bundled::BundledModule,
        staging: &Path,
    ) -> Result<()> {
        let missing = |why: &str| {
            Error::new(
                ErrorCode::Bundled,
                format!("Included module {}: {why}.", m.id),
            )
        };
        let info = source_infos
            .iter()
            .find(|i| i.id() == m.id)
            .ok_or_else(|| missing("it is not in the app"))?;
        let files = bundled::module_files(dir, &info.conf_path, &info.conf)?;
        if files.data.is_empty() {
            return Err(missing("it has no data files"));
        }
        if bundled::digest(dir, &files)? != m.sha256 {
            return Err(missing(
                "its files do not match the checksum in bundled.json",
            ));
        }
        // Copy everything into staging, keeping the layout.
        let stage = staging.join(&m.id);
        for rel in files.all() {
            copy_file(&dir.join(rel), &stage.join(rel))?;
        }
        // Move data first and the conf file last: the conf file is what makes a module exist.
        for rel in files.data.iter().chain(std::iter::once(&files.conf)) {
            let to = self.root.join(rel);
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| Error::io("create a module folder", e))?;
            }
            std::fs::rename(stage.join(rel), &to)
                .map_err(|e| Error::io("move a module into place", e))?;
        }
        Ok(())
    }
}

/// Clears the opened modules when an operation that changes the library starts and again when it
/// ends, however it ends.
struct Forget<'a>(&'a Library);

impl<'a> Forget<'a> {
    fn new(lib: &'a Library) -> Forget<'a> {
        lib.forget_opened();
        Forget(lib)
    }
}

impl Drop for Forget<'_> {
    fn drop(&mut self) {
        self.0.forget_opened();
        self.0.tell(Change::Done);
    }
}

fn remove_block(kind: ModuleKind, required: bool, bibles: usize) -> Option<RemoveBlock> {
    if required {
        return Some(RemoveBlock {
            code: ErrorCode::RequiredModule,
            message: "Required by the app".into(),
        });
    }
    if kind == ModuleKind::Bible && bibles <= 1 {
        return Some(RemoveBlock {
            code: ErrorCode::LastBible,
            message: "The app needs at least one Bible".into(),
        });
    }
    None
}

fn copy_file(from: &Path, to: &Path) -> Result<()> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| Error::io("create a staging folder", e))?;
    }
    std::fs::copy(from, to)
        .map(|_| ())
        .map_err(|e| Error::io("copy a module file", e))
}

fn remove_file(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Error::io("remove a module file", e)),
    }
}

/// Remove the folders above `rel` that are now empty, stopping at the module root and at the two
/// top folders `mods.d` and `modules`.
pub(crate) fn prune_empty_dirs(root: &Path, rel: &str) {
    let mut parts: Vec<&str> = rel.split('/').collect();
    parts.pop();
    while parts.len() > 1 {
        let dir = root.join(parts.join("/"));
        if std::fs::remove_dir(&dir).is_err() {
            break;
        }
        parts.pop();
    }
}
