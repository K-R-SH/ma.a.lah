//! Importing modules from a folder or a zip file.
//!
//! The source is never trusted. A zip is checked entry by entry before anything is written, the
//! files it holds are extracted into a staging folder inside the library, the modules found there
//! are checked, and only then are they moved into place, data files first and the conf file last.
//! If anything fails, what was moved is removed again, so the library is as it was.

use crate::cleanup;
use crate::count::count;
use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use jsword_rs::module::{discover, ModuleInfo};
use jsword_rs::storage::FsStorage;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::bundled::{self, Folder, ModuleFiles};
use crate::error::{Error, ErrorCode, Result};

/// How deep below the chosen folder or inside the archive `mods.d` may be.
const MAX_ROOT_DEPTH: usize = 3;

/// Why a module in the source was not imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SkipReason {
    /// The app cannot read this kind of module.
    Unsupported,
    /// A module with this id is already in the library.
    AlreadyInstalled,
    /// Its files would replace files that are already in the library.
    Conflict,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Skipped {
    pub id: String,
    pub reason: SkipReason,
}

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    /// Ids of the modules added to the library, sorted.
    pub imported: Vec<String>,
    pub skipped: Vec<Skipped>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ImportStage {
    /// Reading the archive or folder: `done` of `total` files.
    Reading,
    /// Moving modules into the library: `done` of `total` modules.
    Installing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportProgress {
    pub stage: ImportStage,
    pub done: u32,
    pub total: u32,
}

/// What an import accepts. Bytes are counted as they are written, never taken from the archive.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub entries: usize,
    pub total_bytes: u64,
    pub file_bytes: u64,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            entries: 100_000,
            total_bytes: 4 << 30,
            file_bytes: 2 << 30,
        }
    }
}

fn err(code: ErrorCode, message: impl Into<String>) -> Error {
    Error::new(code, message)
}

fn too_large(what: &str) -> Error {
    err(
        ErrorCode::TooLarge,
        format!("{what} is larger than the import accepts."),
    )
}

/// Counts the bytes written by one import against its limits.
pub(crate) struct Budget {
    pub(crate) limits: Limits,
    pub(crate) total: u64,
}

enum CopyError {
    Read(std::io::Error),
    Write(std::io::Error),
    TooLarge,
}

impl Budget {
    fn copy(
        &mut self,
        from: &mut dyn Read,
        to: &mut dyn Write,
    ) -> std::result::Result<(), CopyError> {
        let mut buf = vec![0u8; 64 * 1024];
        let mut file = 0u64;
        loop {
            let n = from.read(&mut buf).map_err(CopyError::Read)?;
            if n == 0 {
                return Ok(());
            }
            file += n as u64;
            self.total += n as u64;
            if file > self.limits.file_bytes || self.total > self.limits.total_bytes {
                return Err(CopyError::TooLarge);
            }
            to.write_all(buf.get(..n).unwrap_or_default())
                .map_err(CopyError::Write)?;
        }
    }
}

/// The parts of an archive entry name, or why the name is not safe. Names are taken as stored.
fn safe_parts(name: &str) -> Result<Vec<&str>> {
    let unsafe_path = |why: &str| {
        err(
            ErrorCode::UnsafePath,
            format!(
                "The archive entry \"{}\" has a path that is not safe ({why}). Nothing was imported.",
                name.escape_debug()
            ),
        )
    };
    if name.is_empty() {
        return Err(unsafe_path("it is empty"));
    }
    if name.starts_with('/') {
        return Err(unsafe_path("it is absolute"));
    }
    if name.contains('\\') || name.contains('\0') || name.chars().any(char::is_control) {
        return Err(unsafe_path("it has a backslash or a control character"));
    }
    let trimmed = name.strip_suffix('/').unwrap_or(name);
    let parts: Vec<&str> = trimmed.split('/').collect();
    for part in &parts {
        if part.is_empty() || *part == "." {
            return Err(unsafe_path("it has an empty part"));
        }
        if *part == ".." {
            return Err(unsafe_path("it leaves the module folder"));
        }
        if part.contains(':') {
            return Err(unsafe_path("it has a drive or stream marker"));
        }
        if part.ends_with('.') || part.ends_with(' ') || is_reserved_name(part) {
            return Err(unsafe_path("it is a name Windows does not allow"));
        }
    }
    Ok(parts)
}

fn is_reserved_name(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or(part).to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || matches!(
            stem.as_bytes(),
            [b'C', b'O', b'M', b'1'..=b'9'] | [b'L', b'P', b'T', b'1'..=b'9']
        )
}

/// The shallowest folders that hold a `mods.d` folder with a conf file in it, from the names of
/// all files of an archive. Each is a list of path parts, possibly empty.
fn zip_roots(files: &[Vec<&str>]) -> Vec<Vec<String>> {
    let mut best: Option<usize> = None;
    let mut roots: BTreeSet<Vec<String>> = BTreeSet::new();
    for parts in files {
        let Some(i) = parts.iter().position(|p| *p == "mods.d") else {
            continue;
        };
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "SWORD names these files in lower case"
        )]
        let is_conf = parts.len() == i + 2 && parts.last().is_some_and(|p| p.ends_with(".conf"));
        if i > MAX_ROOT_DEPTH || !is_conf {
            continue;
        }
        match best {
            Some(b) if b < i => continue,
            Some(b) if b > i => roots.clear(),
            _ => {}
        }
        best = Some(i);
        roots.insert(parts.iter().take(i).map(|s| (*s).to_owned()).collect());
    }
    roots.into_iter().collect()
}

fn bad_archive(path: &Path, why: impl std::fmt::Display) -> Error {
    err(
        ErrorCode::BadArchive,
        format!(
            "{} is not a zip file the app can read: {why}.",
            file_name(path)
        ),
    )
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// Extract the module folders of every root in a zip into `staging/zip-<n>`, returning those
/// folders. Everything in the archive is checked first; nothing is written if a name is unsafe.
pub(crate) fn extract_zip(
    zip_path: &Path,
    staging: &Path,
    budget: &mut Budget,
    progress: &mut dyn FnMut(ImportProgress),
) -> Result<Vec<PathBuf>> {
    let file = File::open(zip_path).map_err(|e| Error::io("open the file", e))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| bad_archive(zip_path, e))?;
    if zip.len() > budget.limits.entries {
        return Err(too_large("The archive"));
    }

    // Pass 1: names, kinds and sizes, without reading any data.
    let mut names: Vec<(usize, String)> = Vec::new();
    let mut declared = 0u64;
    for i in 0..zip.len() {
        let entry = zip.by_index_raw(i).map_err(|e| bad_archive(zip_path, e))?;
        let name = entry
            .name()
            .map_err(|e| bad_archive(zip_path, e))?
            .into_owned();
        safe_parts(&name)?;
        if entry.is_symlink() {
            return Err(err(
                ErrorCode::UnsafePath,
                format!(
                    "The archive entry \"{}\" is a symbolic link. Nothing was imported.",
                    name.escape_debug()
                ),
            ));
        }
        if entry.is_dir() {
            continue;
        }
        declared = declared.saturating_add(entry.size());
        names.push((i, name));
    }
    if declared > budget.limits.total_bytes {
        return Err(too_large("The archive"));
    }
    let parts: Vec<Vec<&str>> = names
        .iter()
        .map(|(_, n)| safe_parts(n))
        .collect::<Result<_>>()?;
    let roots = zip_roots(&parts);

    // Which files to take: under `<root>/mods.d/` or `<root>/modules/`.
    let mut take: Vec<(usize, usize, String)> = Vec::new(); // (zip index, root index, path in module root)
    let mut seen = BTreeSet::new();
    for ((index, _), p) in names.iter().zip(&parts) {
        for (r, root) in roots.iter().enumerate() {
            let n = root.len();
            let Some((head, tail)) = p.split_at_checked(n) else {
                continue;
            };
            if tail.len() > 1
                && head.iter().zip(root).all(|(a, b)| a == b)
                && matches!(tail.first(), Some(&("mods.d" | "modules")))
            {
                let rel = tail.join("/");
                if !seen.insert((r, rel.to_ascii_lowercase())) {
                    return Err(err(
                        ErrorCode::BadArchive,
                        format!("The archive holds \"{rel}\" twice (names that differ only in capitals)."),
                    ));
                }
                take.push((*index, r, rel));
            }
        }
    }

    let total = count(take.len());
    let dirs: Vec<PathBuf> = (0..roots.len())
        .map(|r| staging.join(format!("zip-{r}")))
        .collect();
    for (done, (index, r, rel)) in take.iter().enumerate() {
        progress(ImportProgress {
            stage: ImportStage::Reading,
            done: count(done),
            total,
        });
        let mut entry = zip.by_index(*index).map_err(|e| bad_archive(zip_path, e))?;
        #[expect(
            clippy::indexing_slicing,
            reason = "one folder was made for each root index"
        )]
        let dest = dirs[*r].join(rel);
        write_file(&mut entry, &dest, budget, &|e| {
            bad_archive(
                zip_path,
                format!("entry \"{}\" is damaged ({e})", rel.escape_debug()),
            )
        })?;
    }
    progress(ImportProgress {
        stage: ImportStage::Reading,
        done: total,
        total,
    });
    Ok(dirs)
}

/// Write `from` to a new file at `dest`. A read error is turned into an error by `on_read`.
fn write_file(
    from: &mut dyn Read,
    dest: &Path,
    budget: &mut Budget,
    on_read: &dyn Fn(std::io::Error) -> Error,
) -> Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| Error::io("create a staging folder", e))?;
    }
    let mut out = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dest)
        .map_err(|e| Error::io("create a staging file", e))?;
    budget.copy(from, &mut out).map_err(|e| match e {
        CopyError::Read(e) => on_read(e),
        CopyError::Write(e) => Error::io("write a staging file", e),
        CopyError::TooLarge => too_large("A file in the source"),
    })
}

/// A folder is a real directory, not a link to one.
fn is_real_dir(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.is_dir())
}

/// The shallowest folders under `source` (and `source` itself) that hold a `mods.d` folder.
fn folder_roots(source: &Path) -> Result<Vec<PathBuf>> {
    let mut level = vec![source.to_path_buf()];
    for depth in 0..=MAX_ROOT_DEPTH {
        let hits: Vec<PathBuf> = level
            .iter()
            .filter(|d| is_real_dir(&d.join("mods.d")))
            .cloned()
            .collect();
        if !hits.is_empty() {
            return Ok(hits);
        }
        if depth == MAX_ROOT_DEPTH {
            break;
        }
        let mut next = Vec::new();
        for d in &level {
            let entries = fs::read_dir(d).map_err(|e| Error::io("read the folder", e))?;
            for entry in entries {
                let path = entry.map_err(|e| Error::io("read the folder", e))?.path();
                if is_real_dir(&path) {
                    next.push(path);
                }
            }
        }
        next.sort();
        level = next;
    }
    Ok(Vec::new())
}

/// Fail if anything below `dir` is a link: a link could point outside the folder that was chosen.
fn reject_links(dir: &Path) -> Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(Error::io("read the folder", e)),
    };
    for entry in entries {
        let entry = entry.map_err(|e| Error::io("read the folder", e))?;
        let ty = entry
            .file_type()
            .map_err(|e| Error::io("read the folder", e))?;
        if ty.is_symlink() {
            return Err(err(
                ErrorCode::UnsafePath,
                format!(
                    "\"{}\" is a symbolic link. Nothing was imported.",
                    entry.path().display()
                ),
            ));
        }
        if ty.is_dir() {
            reject_links(&entry.path())?;
        }
    }
    Ok(())
}

/// A module that passed the checks.
pub(crate) struct Accepted {
    pub(crate) id: String,
    pub(crate) files: ModuleFiles,
}

/// Check the modules in `root`. Accepted modules are added to `accepted`; the others to `skipped`.
fn check_root(
    root: &Path,
    installed: &BTreeSet<String>,
    folders: &mut Vec<Folder>,
    library_root: &Path,
    claimed: &mut BTreeSet<String>,
    accepted: &mut Vec<Accepted>,
    skipped: &mut Vec<Skipped>,
) -> Result<usize> {
    let infos = discover(&FsStorage::new(root)).map_err(|e| {
        err(
            ErrorCode::Module,
            format!("The modules cannot be read: {e}"),
        )
    })?;
    let found = infos.len();
    for info in infos {
        let id = info.id().to_owned();
        let mut skip = |reason| {
            skipped.push(Skipped {
                id: id.clone(),
                reason,
            });
        };
        if !info.conf.supported || info.book_type().is_none() {
            skip(SkipReason::Unsupported);
            continue;
        }
        if installed.contains(&id.to_ascii_lowercase()) {
            skip(SkipReason::AlreadyInstalled);
            continue;
        }
        let Some(folder) = Folder::of(&info.conf) else {
            skip(SkipReason::Unsupported);
            continue;
        };
        let files = bundled::module_files(root, &info.conf_path, &info.conf)?;
        if files.data.is_empty() {
            return Err(err(
                ErrorCode::Module,
                format!("Module {id} has no data files in the source."),
            ));
        }
        let rels: Vec<&str> = files.all();
        let clash = rels
            .iter()
            .any(|r| library_root.join(r).exists() || claimed.contains(&r.to_ascii_lowercase()));
        if clash
            || claimed.contains(&format!("id:{}", id.to_ascii_lowercase()))
            || folders.iter().any(|f| f.overlaps(&folder))
        {
            skip(SkipReason::Conflict);
            continue;
        }
        claimed.extend(rels.iter().map(|r| r.to_ascii_lowercase()));
        claimed.insert(format!("id:{}", id.to_ascii_lowercase()));
        folders.push(folder);
        accepted.push(Accepted { id, files });
    }
    Ok(found)
}

/// Move the accepted modules from their staging roots into the library. Data files go first and
/// the conf file last. On any failure everything moved so far is removed again.
pub(crate) fn commit(
    library_root: &Path,
    modules: &[(&Path, &Accepted)],
    progress: &mut dyn FnMut(ImportProgress),
    before_each_file: &mut dyn FnMut(usize) -> std::io::Result<()>,
) -> Result<()> {
    let mut moved: Vec<String> = Vec::new();
    let total = count(modules.len());
    let mut n = 0usize;
    let result = (|| -> Result<()> {
        for (i, (stage, m)) in modules.iter().enumerate() {
            progress(ImportProgress {
                stage: ImportStage::Installing,
                done: count(i),
                total,
            });
            let ordered = m.files.data.iter().chain(std::iter::once(&m.files.conf));
            for rel in ordered {
                before_each_file(n).map_err(|e| Error::io("move a module into place", e))?;
                n += 1;
                let to = library_root.join(rel);
                if let Some(parent) = to.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| Error::io("create a module folder", e))?;
                }
                fs::rename(stage.join(rel), &to)
                    .map_err(|e| Error::io("move a module into place", e))?;
                moved.push(rel.clone());
            }
        }
        Ok(())
    })();
    if result.is_err() {
        // Conf files first, so a module disappears from the list before its data does.
        for rel in moved.iter().rev() {
            cleanup::report("remove a file", fs::remove_file(library_root.join(rel)));
        }
        for rel in &moved {
            crate::library::prune_empty_dirs(library_root, rel);
        }
    }
    result
}

/// Import everything importable from `source` into the library at `library_root`.
/// The caller holds the library lock.
pub(crate) fn run(
    library_root: &Path,
    installed: Installed,
    source: &Path,
    limits: Limits,
    progress: &mut dyn FnMut(ImportProgress),
    before_each_file: &mut dyn FnMut(usize) -> std::io::Result<()>,
) -> Result<ImportReport> {
    let staging = library_root.join(".staging").join("import");
    cleanup::report("remove a folder", fs::remove_dir_all(&staging));
    fs::create_dir_all(&staging).map_err(|e| Error::io("create the staging folder", e))?;
    let result = run_staged(
        library_root,
        installed,
        source,
        limits,
        &staging,
        progress,
        before_each_file,
    );
    cleanup::report(
        "remove a folder",
        fs::remove_dir_all(library_root.join(".staging")),
    );
    result
}

fn run_staged(
    library_root: &Path,
    mut installed: Installed,
    source: &Path,
    limits: Limits,
    staging: &Path,
    progress: &mut dyn FnMut(ImportProgress),
    before_each_file: &mut dyn FnMut(usize) -> std::io::Result<()>,
) -> Result<ImportReport> {
    let meta = fs::symlink_metadata(source).map_err(|e| Error::io("open the source", e))?;
    let mut budget = Budget { limits, total: 0 };
    let from_folder = meta.is_dir();

    let roots: Vec<PathBuf> = if from_folder {
        let roots = folder_roots(source)?;
        for r in &roots {
            reject_links(&r.join("mods.d"))?;
            reject_links(&r.join("modules"))?;
        }
        roots
    } else if meta.is_file() {
        extract_zip(source, staging, &mut budget, progress)?
    } else {
        return Err(err(
            ErrorCode::BadArchive,
            format!("{} is neither a folder nor a zip file.", file_name(source)),
        ));
    };

    let mut claimed = BTreeSet::new();
    let mut accepted: Vec<(usize, Accepted)> = Vec::new();
    let mut skipped = Vec::new();
    let mut found = 0;
    for (r, root) in roots.iter().enumerate() {
        let mut batch = Vec::new();
        found += check_root(
            root,
            &installed.ids,
            &mut installed.folders,
            library_root,
            &mut claimed,
            &mut batch,
            &mut skipped,
        )?;
        accepted.extend(batch.into_iter().map(|m| (r, m)));
    }
    if found == 0 {
        return Err(err(
            ErrorCode::NoModules,
            format!("{} holds no modules.", file_name(source)),
        ));
    }

    // A folder is copied into staging now, so that moving it is the same step as for a zip.
    let stage_roots: Vec<PathBuf> = if from_folder {
        let total: usize = accepted.iter().map(|(_, m)| m.files.all().len()).sum();
        let mut done = 0u32;
        let mut staged = Vec::new();
        for (r, root) in roots.iter().enumerate() {
            let dir = staging.join(format!("dir-{r}"));
            for (_, m) in accepted.iter().filter(|(i, _)| *i == r) {
                for rel in m.files.all() {
                    progress(ImportProgress {
                        stage: ImportStage::Reading,
                        done,
                        total: count(total),
                    });
                    done += 1;
                    let mut f = File::open(root.join(rel))
                        .map_err(|e| Error::io("read a module file", e))?;
                    write_file(&mut f, &dir.join(rel), &mut budget, &|e| {
                        Error::io("read a module file", e)
                    })?;
                }
            }
            staged.push(dir);
        }
        staged
    } else {
        roots
    };

    #[expect(
        clippy::indexing_slicing,
        reason = "each module was accepted from one of these roots"
    )]
    let modules: Vec<(&Path, &Accepted)> = accepted
        .iter()
        .map(|(r, m)| (stage_roots[*r].as_path(), m))
        .collect();
    commit(library_root, &modules, progress, before_each_file)?;
    progress(ImportProgress {
        stage: ImportStage::Installing,
        done: count(modules.len()),
        total: count(modules.len()),
    });

    let mut imported: Vec<String> = accepted.iter().map(|(_, m)| m.id.clone()).collect();
    imported.sort();
    skipped.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(ImportReport { imported, skipped })
}

/// What the library already holds, as far as an import has to keep clear of it.
pub(crate) struct Installed {
    /// Module ids, lower case.
    ids: BTreeSet<String>,
    /// The data folders that are a module's own.
    folders: Vec<Folder>,
}

impl Installed {
    pub(crate) fn of(infos: &[ModuleInfo]) -> Installed {
        Installed {
            ids: infos.iter().map(|i| i.id().to_ascii_lowercase()).collect(),
            folders: infos.iter().filter_map(|i| Folder::of(&i.conf)).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, rel: &str, data: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, data).unwrap();
    }

    fn module(id: &str, data: &[&str]) -> Accepted {
        Accepted {
            id: id.to_owned(),
            files: ModuleFiles {
                conf: format!("mods.d/{id}.conf"),
                data: data.iter().map(|s| (*s).to_owned()).collect(),
            },
        }
    }

    fn all_files(dir: &Path) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            for e in fs::read_dir(&d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    out.push(p.strip_prefix(dir).unwrap().to_string_lossy().into_owned());
                }
            }
        }
        out.sort();
        out
    }

    #[test]
    fn a_failure_part_way_removes_everything_that_was_moved() {
        let tmp = tempfile::tempdir().unwrap();
        let stage = tmp.path().join("stage");
        let lib = tmp.path().join("lib");
        write(&lib, "mods.d/old.conf", "[Old]");
        // Moving takes the files out of staging, so each run needs them again.
        let fill = || {
            for m in ["a", "b"] {
                write(&stage, &format!("mods.d/{m}.conf"), "x");
                write(&stage, &format!("modules/texts/{m}/ot.bzs"), "x");
                write(&stage, &format!("modules/texts/{m}/nt.bzs"), "x");
            }
        };
        fill();
        let a = module("a", &["modules/texts/a/nt.bzs", "modules/texts/a/ot.bzs"]);
        let b = module("b", &["modules/texts/b/nt.bzs", "modules/texts/b/ot.bzs"]);
        let modules = [(stage.as_path(), &a), (stage.as_path(), &b)];

        // Fail before the fifth file: the whole of `a` and part of `b` have been moved.
        let e = commit(&lib, &modules, &mut |_| {}, &mut |n| {
            if n == 4 {
                Err(std::io::Error::other("disk full"))
            } else {
                Ok(())
            }
        })
        .unwrap_err();
        assert_eq!(e.code, ErrorCode::Io);
        assert_eq!(all_files(&lib), ["mods.d/old.conf"]);

        fill();
        // Without a failure everything arrives, conf files last within each module.
        commit(&lib, &modules, &mut |_| {}, &mut |_| Ok(())).unwrap();
        assert_eq!(all_files(&lib).len(), 7);
    }

    #[test]
    fn names_are_checked_as_stored() {
        assert_eq!(safe_parts("a/b.txt").unwrap(), ["a", "b.txt"]);
        assert_eq!(safe_parts("a/").unwrap(), ["a"]);
        for bad in [
            "",
            "/a",
            "a/../b",
            "..",
            "a\\b",
            "a//b",
            "a/./b",
            "c:/x",
            "com1",
            "a/aux.txt",
            "x.",
            "a\u{7}b",
        ] {
            assert_eq!(
                safe_parts(bad).unwrap_err().code,
                ErrorCode::UnsafePath,
                "{bad:?}"
            );
        }
        safe_parts("com0").unwrap();
        safe_parts("modules/texts/ztext/asv/ot.bzs").unwrap();
    }

    #[test]
    fn shallowest_roots_win() {
        let files: Vec<Vec<&str>> = vec![
            vec!["old", "deep", "mods.d", "x.conf"],
            vec!["pack", "mods.d", "a.conf"],
            vec!["other", "mods.d", "b.conf"],
            vec!["pack", "mods.d", "notes.txt"],
            vec!["a", "b", "c", "d", "mods.d", "too-deep.conf"],
        ];
        assert_eq!(zip_roots(&files), [["other"], ["pack"]]);
    }
}
