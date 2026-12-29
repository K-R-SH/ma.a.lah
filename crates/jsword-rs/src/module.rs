//! Module discovery: which modules does a module root hold, and what do their
//! configuration files say.

use crate::conf::{BookType, Conf};
use crate::error::{Error, Result};
use crate::storage::Storage;

/// A module found under `mods.d`.
#[derive(Debug, Clone)]
pub struct ModuleInfo {
    /// Path of the conf file relative to the module root, for example `mods.d/kjv.conf`.
    pub conf_path: String,
    pub conf: Conf,
}

impl ModuleInfo {
    /// The module id (`[Name]` line of the conf file).
    #[must_use]
    pub fn id(&self) -> &str {
        &self.conf.initials
    }

    /// `JSword`'s category name, for example `Biblical Texts`.
    #[must_use]
    pub fn category(&self) -> &str {
        self.conf.get("Category").unwrap_or("Other")
    }

    #[must_use]
    pub fn book_type(&self) -> Option<BookType> {
        self.conf.book_type
    }

    /// `CipherKey` is declared and no key was supplied (the value is empty).
    #[must_use]
    pub fn needs_key(&self) -> bool {
        self.conf.is_locked()
    }

    /// Declared features, including the ones `JSword` derives from `GlobalOptionFilter`.
    #[must_use]
    pub fn features(&self) -> &[String] {
        self.conf.get_all("Feature")
    }
}

/// List the modules in a module root (a folder holding `mods.d` and `modules`).
///
/// Every `mods.d/*.conf` file (except names starting with `globals.`) is parsed. A module whose
/// conf is not valid UTF-8 is still listed; a warning is kept in `conf.warnings`.
/// Modules `JSword` would not offer (no `ModDrv`) are listed too, with `conf.supported == false`;
/// use [`supported`] to filter them out. The list is sorted by module id.
pub fn discover(storage: &dyn Storage) -> Result<Vec<ModuleInfo>> {
    let names = match storage.list("mods.d") {
        Ok(n) => n,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(Error::Storage {
                path: "mods.d".into(),
                source: e,
            })
        }
    };
    let mut out = Vec::new();
    for name in names {
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "JSword takes only the lower-case ending"
        )]
        if name.starts_with("globals.") || !name.ends_with(".conf") {
            continue;
        }
        let path = format!("mods.d/{name}");
        let bytes = storage.read(&path).map_err(|e| Error::Storage {
            path: path.clone(),
            source: e,
        })?;
        let internal = name.strip_suffix(".conf").unwrap_or(&name);
        out.push(ModuleInfo {
            conf_path: path,
            conf: Conf::parse(internal, &bytes),
        });
    }
    out.sort_by(|a, b| a.conf.initials.cmp(&b.conf.initials));
    Ok(out)
}

/// Only the modules `JSword` would offer.
#[must_use]
pub fn supported(modules: Vec<ModuleInfo>) -> Vec<ModuleInfo> {
    modules.into_iter().filter(|m| m.conf.supported).collect()
}
