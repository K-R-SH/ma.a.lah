//! The builds: one worker thread that indexes one Bible at a time, and what the rest of the app
//! asks about them. The worker opens its own copy of a module, so reading goes on meanwhile.

use crate::cleanup;
use crate::sync::{self, Locked};
use std::collections::{HashMap, VecDeque};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use jsword_rs::module::{discover, supported, ModuleInfo};
use jsword_rs::storage::FsStorage;
use jsword_rs::sword::Module;

use super::index::{self, Built, Meta};
use super::{IndexEvent, IndexState, IndexStatus, Progress};
use crate::bundled;
use crate::error::{Error, ErrorCode, Result};
use crate::library::{kind_of, ModuleKind};

/// How often progress is reported.
const PROGRESS_EVERY: Duration = Duration::from_millis(250);

type Listener = Arc<dyn Fn(IndexEvent) + Send + Sync>;

struct Job {
    module: String,
    cancel: Arc<AtomicBool>,
    progress: Progress,
    /// Where the index goes, once the module's files have been read.
    target: Option<PathBuf>,
}

#[derive(Default)]
struct State {
    queue: VecDeque<String>,
    building: Option<Job>,
    /// Why the last build of a module failed.
    failed: HashMap<String, Error>,
    /// The digest of a module's files, read once until the library changes.
    digests: HashMap<String, String>,
    listener: Option<Listener>,
    stop: bool,
}

struct Shared {
    modules: PathBuf,
    indexes: PathBuf,
    state: Mutex<State>,
    wake: Condvar,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.locked()
    }

    fn infos(&self) -> Result<Vec<ModuleInfo>> {
        discover(&FsStorage::new(&self.modules))
            .map(supported)
            .map_err(|e| {
                Error::new(
                    ErrorCode::Module,
                    format!("The module library cannot be read: {e}"),
                )
            })
    }

    fn info(&self, module: &str) -> Result<ModuleInfo> {
        self.infos()?
            .into_iter()
            .find(|i| i.id() == module && kind_of(i) == ModuleKind::Bible)
            .ok_or_else(|| {
                Error::new(
                    ErrorCode::ModuleNotFound,
                    format!("No Bible named {module} is installed."),
                )
            })
    }

    /// Where the index of the module's present files belongs, and their digest.
    fn place(&self, module: &str) -> Result<(PathBuf, String)> {
        let known = self.state().digests.get(module).cloned();
        let digest = if let Some(d) = known {
            d
        } else {
            let info = self.info(module)?;
            let files = bundled::module_files(&self.modules, &info.conf_path, &info.conf)?;
            let d = bundled::digest(&self.modules, &files)?;
            self.state().digests.insert(module.to_owned(), d.clone());
            d
        };
        Ok((
            self.indexes.join(module).join(index::dir_name(&digest)),
            digest,
        ))
    }

    fn build(&self, module: &str, cancel: &AtomicBool) -> Result<()> {
        let info = self.info(module)?;
        let (target, digest) = self.place(module)?;
        let opened = Module::open(Arc::new(FsStorage::new(&self.modules)), &info)
            .map_err(|e| crate::reading::read_err(module, e))?;
        if let Some(job) = self.state().building.as_mut() {
            job.target = Some(target.clone());
        }
        let mut last: Option<Instant> = None;
        let mut report = |done: u32, total: u32| {
            let listener = {
                let mut state = self.state();
                if let Some(job) = state.building.as_mut() {
                    job.progress = Progress { done, total };
                }
                state.listener.clone()
            };
            if done == total || last.is_none_or(|t| t.elapsed() >= PROGRESS_EVERY) {
                last = Some(Instant::now());
                if let Some(l) = listener {
                    l(IndexEvent::Progress {
                        module: module.to_owned(),
                        done,
                        total,
                    });
                }
            }
        };
        let language = info.conf.get("Lang").unwrap_or("en");
        let built = index::build(&opened, &target, &digest, language, cancel, &mut report)
            .map_err(|e| index::failed(e.message.trim_end_matches('.')))?;
        if let Built::Done = built {
            keep_only(&self.indexes.join(module), &target);
        }
        Ok(())
    }

    fn run(&self) {
        loop {
            let (module, cancel) = {
                let mut state = self.state();
                loop {
                    if state.stop {
                        return;
                    }
                    if let Some(module) = state.queue.pop_front() {
                        let cancel = Arc::new(AtomicBool::new(false));
                        state.building = Some(Job {
                            module: module.clone(),
                            cancel: cancel.clone(),
                            progress: Progress { done: 0, total: 0 },
                            target: None,
                        });
                        break (module, cancel);
                    }
                    state = sync::wait(&self.wake, state);
                }
            };
            // a panic must not take the thread, and the waiting callers, with it
            let result = catch_unwind(AssertUnwindSafe(|| self.build(&module, &cancel)))
                .unwrap_or_else(|_| Err(index::failed("the build stopped unexpectedly")));
            let (listener, error) = {
                let mut state = self.state();
                state.building = None;
                let error = result.err().filter(|_| !cancel.load(Ordering::Relaxed));
                if let Some(e) = &error {
                    state.failed.insert(module.clone(), e.clone());
                }
                (state.listener.clone(), error)
            };
            self.wake.notify_all();
            if let (Some(l), false) = (listener, cancel.load(Ordering::Relaxed)) {
                l(IndexEvent::Done { module, error });
            }
        }
    }
}

/// Delete every index of a module but `keep`.
fn keep_only(folder: &Path, keep: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.path() != keep {
            cleanup::report("remove a folder", std::fs::remove_dir_all(entry.path()));
        }
    }
}

/// The indexes of the library's Bibles and the thread that builds them.
pub struct Search {
    shared: Arc<Shared>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl Search {
    /// `modules` is the library's folder; the indexes are kept under `indexes`.
    #[must_use]
    pub fn new(modules: PathBuf, indexes: PathBuf) -> Search {
        let shared = Arc::new(Shared {
            modules,
            indexes,
            state: Mutex::new(State::default()),
            wake: Condvar::new(),
        });
        let worker = {
            let shared = shared.clone();
            std::thread::Builder::new()
                .name("search-index".into())
                .spawn(move || shared.run())
                .ok()
        };
        Search { shared, worker }
    }

    /// Hear of the builds. The shell turns these into events.
    pub fn on_event(&self, listener: impl Fn(IndexEvent) + Send + Sync + 'static) {
        self.shared.state().listener = Some(Arc::new(listener));
    }

    /// Queue a build of the module's index if it has none. `urgent` puts it at the head of the
    /// queue: someone is waiting for it.
    pub fn ensure_index(&self, module: &str, urgent: bool) -> Result<()> {
        let (dir, _) = self.shared.place(module)?;
        if index::meta(&dir).is_some() {
            return Ok(());
        }
        let mut state = self.shared.state();
        state.failed.remove(module);
        if state.building.as_ref().is_some_and(|j| j.module == module) {
            return Ok(());
        }
        state.queue.retain(|m| m != module);
        if urgent {
            state.queue.push_front(module.to_owned());
        } else {
            state.queue.push_back(module.to_owned());
        }
        drop(state);
        self.shared.wake.notify_all();
        Ok(())
    }

    /// Bring the indexes in line with the library, after an install, an import or a removal and at
    /// start: indexes of modules that are gone or have changed are deleted, half-built ones too,
    /// and every Bible without an index is queued.
    pub fn sync(&self) -> Result<()> {
        let bibles: Vec<String> = self
            .shared
            .infos()?
            .iter()
            .filter(|i| kind_of(i) == ModuleKind::Bible && !i.needs_key())
            .map(|i| i.id().to_owned())
            .collect();
        {
            let mut state = self.shared.state();
            state.digests.clear();
            state.failed.clear();
            state.queue.retain(|m| bibles.contains(m));
        }
        if let Ok(folders) = std::fs::read_dir(&self.shared.indexes) {
            for folder in folders.flatten() {
                let name = folder.file_name().to_string_lossy().into_owned();
                if !bibles.contains(&name) {
                    self.cancel(&name);
                    cleanup::report("remove a folder", std::fs::remove_dir_all(folder.path()));
                }
            }
        }
        for module in &bibles {
            // a module whose files cannot be read does not hold up the others
            let Ok((dir, _)) = self.shared.place(module) else {
                continue;
            };
            // a build of files that have since been replaced starts again
            let busy = self
                .shared
                .state()
                .building
                .as_ref()
                .filter(|j| &j.module == module)
                .map(|j| j.target.as_ref() == Some(&dir));
            match busy {
                Some(false) => self.cancel(module),
                Some(true) => continue,
                None => keep_only(&self.shared.indexes.join(module), &dir),
            }
            self.ensure_index(module, false)?;
        }
        Ok(())
    }

    /// Stop the build of a module, if one runs or waits, and wait for it to end.
    pub(crate) fn cancel(&self, module: &str) {
        let mut state = self.shared.state();
        state.queue.retain(|m| m != module);
        while let Some(job) = state.building.as_ref().filter(|j| j.module == module) {
            job.cancel.store(true, Ordering::Relaxed);
            state = sync::wait(&self.shared.wake, state);
        }
    }

    /// Delete a module's index and build it again: it cannot be read.
    pub(crate) fn rebuild(&self, module: &str) -> Result<()> {
        self.cancel(module);
        let (dir, _) = self.shared.place(module)?;
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(|e| Error::io("delete a damaged index", e))?;
        }
        self.ensure_index(module, true)
    }

    /// The finished index of a module, if it has one.
    pub(crate) fn finished(&self, module: &str) -> Result<Option<(PathBuf, Meta)>> {
        let (dir, _) = self.shared.place(module)?;
        Ok(index::meta(&dir).map(|m| (dir, m)))
    }

    /// The error of the last build of a module, if it failed.
    pub(crate) fn failure(&self, module: &str) -> Option<Error> {
        self.shared.state().failed.get(module).cloned()
    }

    pub(crate) fn progress(&self, module: &str) -> Option<Progress> {
        let state = self.shared.state();
        match &state.building {
            Some(job) if job.module == module => Some(job.progress),
            _ => state
                .queue
                .iter()
                .any(|m| m == module)
                .then_some(Progress { done: 0, total: 0 }),
        }
    }

    /// Where a module's index stands.
    pub fn index_status(&self, module: &str) -> Result<IndexStatus> {
        if let Some((_, meta)) = self.finished(module)? {
            return Ok(IndexStatus {
                state: IndexState::Ready,
                progress: None,
                has_strongs_data: Some(meta.words_with_strongs > 0),
            });
        }
        let progress = self.progress(module);
        Ok(IndexStatus {
            state: if progress.is_some() {
                IndexState::Building
            } else {
                IndexState::NoIndex
            },
            progress,
            has_strongs_data: None,
        })
    }
}

impl Drop for Search {
    /// The app is closing: stop the build that runs. What it wrote is deleted at the next start.
    fn drop(&mut self) {
        {
            let mut state = self.shared.state();
            state.stop = true;
            state.queue.clear();
            if let Some(job) = &state.building {
                job.cancel.store(true, Ordering::Relaxed);
            }
        }
        self.shared.wake.notify_all();
        if let Some(w) = self.worker.take() {
            drop(w.join()); // a worker that panicked has already been reported
        }
    }
}
