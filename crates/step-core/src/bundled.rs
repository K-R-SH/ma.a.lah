//! The modules that come with the app: the manifest, and the files each module is made of.
//!
//! The installer carries a folder with `bundled.json` and the modules in the usual SWORD layout
//! (`mods.d/*.conf`, `modules/...`). `bundled.json` says which modules are included, whether the
//! app requires them, and a SHA-256 of their files.

use std::collections::BTreeSet;
use std::io;
use std::path::Path;

use jsword_rs::conf::Conf;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{Error, ErrorCode, Result};

pub const MANIFEST_FILE: &str = "bundled.json";

/// Modules the app cannot work without, even when no manifest says so.
pub const REQUIRED_IDS: [&str; 2] = ["StrongsGreek", "StrongsHebrew"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub modules: Vec<BundledModule>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundledModule {
    /// The module id (the `[Name]` of its conf file).
    pub id: String,
    pub required: bool,
    /// Hex SHA-256 from [`digest`].
    pub sha256: String,
}

impl Manifest {
    pub fn read(bundled_dir: &Path) -> Result<Manifest> {
        let path = bundled_dir.join(MANIFEST_FILE);
        let bytes = std::fs::read(&path).map_err(|e| Error::io("read bundled.json", e))?;
        serde_json::from_slice(&bytes).map_err(|e| {
            Error::new(
                ErrorCode::Bundled,
                format!("bundled.json is not valid: {e}"),
            )
        })
    }

    pub fn get(&self, id: &str) -> Option<&BundledModule> {
        self.modules.iter().find(|m| m.id == id)
    }
}

/// The files of a module, as paths relative to the module root with `/` as separator.
#[derive(Debug, Clone)]
pub struct ModuleFiles {
    pub conf: String,
    /// Data files, sorted.
    pub data: Vec<String>,
}

impl ModuleFiles {
    /// All files, sorted by path.
    pub fn all(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.data.iter().map(String::as_str).collect();
        v.push(&self.conf);
        v.sort_unstable();
        v
    }
}

/// Find the files that make up a module under `root`: its conf file, and the data files its
/// `DataPath` points to. A `DataPath` ending in `/` is a folder (zText); otherwise it is a file
/// name prefix (`.../dict` means `dict.dat`, `dict.idx` and so on).
pub fn module_files(root: &Path, conf_path: &str, conf: &Conf) -> Result<ModuleFiles> {
    let data_path = conf.data_path().trim_start_matches("./");
    let bad = |why: &str| {
        Error::new(
            ErrorCode::Module,
            format!(
                "Module {} has an unusable data path '{data_path}': {why}.",
                conf.initials
            ),
        )
    };
    if data_path.is_empty() {
        return Err(bad("it is empty"));
    }
    if data_path.starts_with('/') || data_path.split('/').any(|p| p == "..") {
        return Err(bad("it leaves the module folder"));
    }
    let mut data = BTreeSet::new();
    let walk = |dir: &str,
                only_prefix: Option<&str>,
                recurse: bool,
                out: &mut BTreeSet<String>|
     -> io::Result<()> {
        let mut stack = vec![dir.trim_end_matches('/').to_owned()];
        while let Some(rel) = stack.pop() {
            let abs = root.join(&rel);
            let entries = match std::fs::read_dir(&abs) {
                Ok(e) => e,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            };
            for entry in entries {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                let child = format!("{rel}/{name}");
                let ty = entry.file_type()?;
                if ty.is_dir() {
                    if recurse {
                        stack.push(child);
                    }
                } else if only_prefix.map_or(true, |p| name.starts_with(&format!("{p}."))) {
                    out.insert(child);
                }
            }
        }
        Ok(())
    };
    let result = if data_path.ends_with('/') {
        walk(data_path, None, true, &mut data)
    } else {
        let (dir, prefix) = data_path.rsplit_once('/').unwrap_or(("", data_path));
        walk(dir, Some(prefix), false, &mut data)
    };
    result.map_err(|e| Error::io("list the module's files", e))?;
    Ok(ModuleFiles {
        conf: conf_path.to_owned(),
        data: data.into_iter().collect(),
    })
}

/// SHA-256 of a module's files: for every file in path order, the path, a zero byte, the length as
/// eight little-endian bytes, then the content. Hex, lower case.
pub fn digest(root: &Path, files: &ModuleFiles) -> Result<String> {
    let mut h = Sha256::new();
    for rel in files.all() {
        let bytes =
            std::fs::read(root.join(rel)).map_err(|e| Error::io(&format!("read {rel}"), e))?;
        h.update(rel.as_bytes());
        h.update([0u8]);
        h.update((bytes.len() as u64).to_le_bytes());
        h.update(&bytes);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
