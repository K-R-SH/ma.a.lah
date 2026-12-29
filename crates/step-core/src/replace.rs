//! Replacing an installed module's files so that it is never half one version and half another.
//!
//! A journal in `<library>/.backup/<id>/` says which files leave and which arrive. The old files
//! are moved beside it, the new ones are moved in, and only then is it marked done. A journal that
//! is not done is undone: at once when a step fails, or when the library is next opened if the app
//! stopped. The folder is not under `.staging`, which imports delete.

use crate::cleanup;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::bundled::ModuleFiles;
use crate::error::{Error, Result};
use crate::library::prune_empty_dirs;

const BACKUP: &str = ".backup";
const JOURNAL: &str = "journal.json";
const OLD: &str = "old";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Phase {
    /// Old files are leaving; no new file is in the library yet.
    MovingOut,
    /// Every old file has left; new files are arriving.
    MovingIn,
    Done,
}

#[derive(Debug, Serialize, Deserialize)]
struct Journal {
    phase: Phase,
    old: Vec<String>,
    new: Vec<String>,
}

fn write_journal(folder: &Path, journal: &Journal) -> Result<()> {
    let text = serde_json::to_vec(journal)
        .map_err(|e| Error::io("write the replace journal", e.into()))?;
    let tmp = folder.join("journal.tmp");
    fs::File::create(&tmp)
        .and_then(|mut f| {
            std::io::Write::write_all(&mut f, &text)?;
            f.sync_all()
        })
        .and_then(|()| fs::rename(&tmp, folder.join(JOURNAL)))
        .map_err(|e| Error::io("write the update journal", e))
}

/// Data files in order, then the conf file, which is what makes a module exist.
fn conf_last(files: &ModuleFiles) -> Vec<String> {
    let mut all = files.data.clone();
    all.push(files.conf.clone());
    all
}

fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(from, to)
}

/// Replace the files `old` of module `id` under `root` with the files `new` found under `stage`.
/// On failure the old files are put back.
pub(crate) fn replace(
    root: &Path,
    id: &str,
    old: &ModuleFiles,
    stage: &Path,
    new: &ModuleFiles,
) -> Result<()> {
    let folder = root.join(BACKUP).join(id);
    recover_one(root, &folder)?;
    let result = swap(root, &folder, old, stage, new, &mut |_| Ok(()));
    if result.is_err() {
        // If this fails too, the journal stays and the next start finishes the job.
        if let Err(e) = recover_one(root, &folder) {
            eprintln!("could not undo a replace, it is kept for the next start: {e}");
        }
    }
    result
}

/// The steps of a replace, with a hook before each file is moved, for tests.
fn swap(
    root: &Path,
    folder: &Path,
    old: &ModuleFiles,
    stage: &Path,
    new: &ModuleFiles,
    before_each_file: &mut dyn FnMut(usize) -> std::io::Result<()>,
) -> Result<()> {
    fs::create_dir_all(folder).map_err(|e| Error::io("create the backup folder", e))?;
    let mut journal = Journal {
        phase: Phase::MovingOut,
        old: conf_last(old),
        new: conf_last(new),
    };
    write_journal(folder, &journal)?;
    let mut n = 0usize;
    let mut moved = |from: &Path, to: &Path| -> Result<()> {
        before_each_file(n)
            .and_then(|()| move_file(from, to))
            .map_err(|e| Error::io("replace a module file", e))?;
        n += 1;
        Ok(())
    };
    // Conf file first, so the module leaves the list before its data does.
    for rel in journal.old.iter().rev() {
        moved(&root.join(rel), &folder.join(OLD).join(rel))?;
    }
    journal.phase = Phase::MovingIn;
    write_journal(folder, &journal)?;
    for rel in &journal.new {
        moved(&stage.join(rel), &root.join(rel))?;
    }
    journal.phase = Phase::Done;
    write_journal(folder, &journal)?;
    // The new version is in place; a backup that cannot be deleted now is deleted at next start.
    cleanup::report("remove a folder", fs::remove_dir_all(folder));
    for rel in &journal.old {
        prune_empty_dirs(root, rel);
    }
    Ok(())
}

fn recover_one(root: &Path, folder: &Path) -> Result<()> {
    let text = match fs::read(folder.join(JOURNAL)) {
        Ok(text) => text,
        // No journal: nothing was moved.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return remove_folder(folder);
        }
        Err(e) => return Err(Error::io("read the update journal", e)),
    };
    let mut journal: Journal = serde_json::from_slice(&text)
        .map_err(|e| Error::io("read the update journal", std::io::Error::other(e)))?;
    if journal.phase == Phase::Done {
        return remove_folder(folder);
    }
    if journal.phase == Phase::MovingIn {
        for rel in journal.new.iter().rev() {
            match fs::remove_file(root.join(rel)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(Error::io("undo an update", e))
                }
                _ => {}
            }
        }
        // Said before any old file returns, so that stopping here never deletes one.
        journal.phase = Phase::MovingOut;
        write_journal(folder, &journal)?;
    }
    for rel in &journal.old {
        let kept = folder.join(OLD).join(rel);
        if kept.exists() {
            move_file(&kept, &root.join(rel)).map_err(|e| Error::io("undo an update", e))?;
        }
    }
    for rel in &journal.new {
        prune_empty_dirs(root, rel);
    }
    remove_folder(folder)
}

fn remove_folder(folder: &Path) -> Result<()> {
    match fs::remove_dir_all(folder) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(Error::io("delete the update backup", e))
        }
        _ => Ok(()),
    }
}

/// Undo or tidy up every replace that was not finished. One that cannot be handled now is left
/// for the next time.
pub(crate) fn recover(root: &Path) {
    let Ok(folders) = fs::read_dir(root.join(BACKUP)) else {
        return;
    };
    for folder in folders.flatten() {
        if let Err(e) = recover_one(root, &folder.path()) {
            eprintln!("could not finish a replace, it is kept for later: {e}");
        }
    }
    // Only goes when it is empty; a replace left for later keeps it.
    drop(fs::remove_dir(root.join(BACKUP)));
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn write(root: &Path, rel: &str, data: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, data).unwrap();
    }

    fn tree(root: &Path) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(d) = stack.pop() {
            for e in fs::read_dir(&d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    let rel = p.strip_prefix(root).unwrap().to_string_lossy();
                    out.insert(rel.replace('\\', "/"), fs::read_to_string(&p).unwrap());
                }
            }
        }
        out
    }

    fn files(data: &[&str]) -> ModuleFiles {
        ModuleFiles {
            conf: "mods.d/m.conf".into(),
            data: data.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    /// An installed module and a staged new version that shares one file name with it, drops one
    /// and adds one.
    fn set_up(dir: &Path) -> (ModuleFiles, ModuleFiles) {
        let (root, stage) = (dir.join("lib"), dir.join("stage"));
        for rel in ["mods.d/m.conf", "modules/m/a", "modules/m/gone"] {
            write(&root, rel, "old");
        }
        for rel in ["mods.d/m.conf", "modules/m/a", "modules/m/sub/new"] {
            write(&stage, rel, "new");
        }
        (
            files(&["modules/m/a", "modules/m/gone"]),
            files(&["modules/m/a", "modules/m/sub/new"]),
        )
    }

    #[test]
    fn stopping_before_any_file_leaves_the_old_version_after_the_next_start() {
        // Three files leave and three arrive.
        for stop in 0..6 {
            let tmp = tempfile::tempdir().unwrap();
            let (old, new) = set_up(tmp.path());
            let (root, stage) = (tmp.path().join("lib"), tmp.path().join("stage"));
            let before = tree(&root);
            let folder = root.join(BACKUP).join("m");
            swap(&root, &folder, &old, &stage, &new, &mut |n| {
                if n == stop {
                    Err(std::io::Error::other("stopped"))
                } else {
                    Ok(())
                }
            })
            .unwrap_err();
            recover(&root);
            assert_eq!(tree(&root), before, "stopped before file {stop}");
            assert!(!root.join(BACKUP).exists());
        }
    }

    #[test]
    fn stopping_while_undoing_still_ends_with_the_old_version() {
        let tmp = tempfile::tempdir().unwrap();
        let (old, _) = set_up(tmp.path());
        let root = tmp.path().join("lib");
        let before = tree(&root);
        // The undo has removed the new files and put one old file back.
        let folder = root.join(BACKUP).join("m");
        for rel in ["mods.d/m.conf", "modules/m/gone"] {
            move_file(&root.join(rel), &folder.join(OLD).join(rel)).unwrap();
        }
        let journal = Journal {
            phase: Phase::MovingOut,
            old: conf_last(&old),
            new: vec!["modules/m/a".into(), "mods.d/m.conf".into()],
        };
        write_journal(&folder, &journal).unwrap();
        recover(&root);
        assert_eq!(tree(&root), before);
    }

    #[test]
    fn a_finished_replace_keeps_the_new_version() {
        let tmp = tempfile::tempdir().unwrap();
        let (old, new) = set_up(tmp.path());
        let (root, stage) = (tmp.path().join("lib"), tmp.path().join("stage"));
        let after = tree(&stage);
        replace(&root, "m", &old, &stage, &new).unwrap();
        assert_eq!(tree(&root), after);
        recover(&root);
        assert_eq!(tree(&root), after);
    }

    #[test]
    fn a_failed_replace_is_undone_at_once() {
        let tmp = tempfile::tempdir().unwrap();
        let (old, new) = set_up(tmp.path());
        let (root, stage) = (tmp.path().join("lib"), tmp.path().join("stage"));
        let before = tree(&root);
        fs::remove_file(stage.join("modules/m/sub/new")).unwrap();
        replace(&root, "m", &old, &stage, &new).unwrap_err();
        assert_eq!(tree(&root), before);
    }
}
