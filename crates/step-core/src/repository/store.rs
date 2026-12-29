//! The list of repositories: the ones that come with the app, what the user added or turned off,
//! and whether the notice before the first request was accepted. Kept in `repositories.json`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{Error, ErrorCode, Result};

const FILE_NAME: &str = "repositories.json";
const FILE_VERSION: u32 = 1;
const NAME_MAX: usize = 60;

/// Where modules are listed and downloaded from: a name and two HTTPS folders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Repository {
    pub id: String,
    pub name: String,
    /// The folder that holds `mods.d.tar.gz`.
    pub catalog_url: String,
    /// The folder that holds one zip per module.
    pub package_url: String,
    pub enabled: bool,
    /// Comes with the app, so it can be turned off but not removed.
    pub built_in: bool,
}

/// The repositories and whether the app may contact them yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryList {
    pub repositories: Vec<Repository>,
    pub notice_accepted: bool,
}

fn built_in() -> Vec<Repository> {
    const CROSSWIRE: &str = "https://crosswire.org/ftpmirror/pub/sword";
    let of = |id: &str, name: &str, catalog: String, package: String, enabled| Repository {
        id: id.into(),
        name: name.into(),
        catalog_url: catalog,
        package_url: package,
        enabled,
        built_in: true,
    };
    // The order matters: an imported module takes its update from the first that has it.
    vec![
        of(
            "crosswire",
            "CrossWire",
            format!("{CROSSWIRE}/raw"),
            format!("{CROSSWIRE}/packages/rawzip"),
            true,
        ),
        of(
            "ebible",
            "eBible.org",
            "https://ebible.org/sword".into(),
            "https://ebible.org/sword/zip".into(),
            true,
        ),
        of(
            "crosswire-beta",
            "CrossWire Beta",
            format!("{CROSSWIRE}/betaraw"),
            format!("{CROSSWIRE}/betapackages/rawzip"),
            false,
        ),
    ]
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Stored {
    version: u32,
    notice_accepted: bool,
    /// What the user chose for a repository that comes with the app.
    enabled: BTreeMap<String, bool>,
    added: Vec<Repository>,
    /// The highest number an added repository has had, so that an id is never given twice.
    last_added: u64,
    /// The repository each downloaded module came from, by module id.
    origins: BTreeMap<String, String>,
}

/// An id is also a folder name, so only these characters are accepted.
fn usable_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorCode::InvalidRepository, message)
}

/// The address as it is kept: HTTPS, a host, no sign-in, query or fragment, no closing `/`.
fn address(text: &str) -> Result<String> {
    let text = text.trim();
    let uri: ureq::http::Uri = text
        .parse()
        .map_err(|_not_a_uri| invalid(format!("\"{text}\" is not a web address.")))?;
    if uri.scheme_str() != Some("https") {
        return Err(invalid(
            "Only addresses that start with https:// can be used.",
        ));
    }
    let plain = uri.host().is_some_and(|h| !h.is_empty())
        && uri.authority().is_some_and(|a| !a.as_str().contains('@'))
        && uri.query().is_none()
        && !text.contains('#');
    if !plain {
        return Err(invalid(
            "Use the address of a folder, without a user name, \"?\" or \"#\".",
        ));
    }
    Ok(text.trim_end_matches('/').to_owned())
}

impl Stored {
    fn list(&self) -> Vec<Repository> {
        let mut all = built_in();
        for r in &mut all {
            if let Some(&on) = self.enabled.get(&r.id) {
                r.enabled = on;
            }
        }
        all.extend(self.added.iter().cloned());
        all
    }

    /// Drop what a hand-edited file may hold that the app would not have written.
    fn clean(mut self) -> Stored {
        let mut taken: Vec<String> = built_in().into_iter().map(|r| r.id).collect();
        self.added.retain_mut(|r| {
            let ok = usable_id(&r.id)
                && !taken.contains(&r.id)
                && address(&r.catalog_url).is_ok()
                && address(&r.package_url).is_ok();
            r.built_in = false;
            taken.push(r.id.clone());
            ok
        });
        self
    }
}

/// The file and its in-memory copy. The caller holds the lock around it.
pub(super) struct Store {
    path: PathBuf,
    stored: Stored,
}

impl Store {
    /// A missing file gives the defaults. A damaged one is renamed to `repositories.json.bad`.
    pub(super) fn open(config_dir: &Path) -> Result<Store> {
        std::fs::create_dir_all(config_dir)
            .map_err(|e| Error::io("create the settings folder", e))?;
        let path = config_dir.join(FILE_NAME);
        let stored = match std::fs::read(&path) {
            Ok(bytes) => {
                if let Ok(s) = serde_json::from_slice::<Stored>(&bytes) {
                    s.clean()
                } else {
                    let bad = config_dir.join(format!("{FILE_NAME}.bad"));
                    std::fs::rename(&path, bad)
                        .map_err(|e| Error::io("keep the unreadable repository list", e))?;
                    Stored::default()
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Stored::default(),
            Err(e) => return Err(Error::io("read the repository list", e)),
        };
        Ok(Store { path, stored })
    }

    pub(super) fn list(&self) -> RepositoryList {
        RepositoryList {
            repositories: self.stored.list(),
            notice_accepted: self.stored.notice_accepted,
        }
    }

    pub(super) fn get(&self, id: &str) -> Result<Repository> {
        self.stored
            .list()
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| invalid(format!("There is no repository named {id}.")))
    }

    pub(super) fn origin(&self, module: &str) -> Option<String> {
        self.stored.origins.get(module).cloned()
    }

    pub(super) fn set_origin(&mut self, module: &str, repository: Option<&str>) -> Result<()> {
        let mut next = self.stored.clone();
        let changed = match repository {
            Some(r) => {
                next.origins
                    .insert(module.to_owned(), r.to_owned())
                    .as_deref()
                    != Some(r)
            }
            None => next.origins.remove(module).is_some(),
        };
        if changed {
            self.save(next)?;
        }
        Ok(())
    }

    /// Save, then apply. On failure the list stays as it was.
    fn save(&mut self, mut next: Stored) -> Result<()> {
        next.version = FILE_VERSION;
        let text = serde_json::to_string_pretty(&next)
            .map_err(|e| Error::io("write the repository list", e.into()))?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(|e| Error::io("write the repository list", e))?;
        std::fs::rename(&tmp, &self.path).map_err(|e| Error::io("save the repository list", e))?;
        self.stored = next;
        Ok(())
    }

    pub(super) fn accept_notice(&mut self) -> Result<()> {
        let mut next = self.stored.clone();
        next.notice_accepted = true;
        self.save(next)
    }

    pub(super) fn add(&mut self, name: &str, catalog: &str, package: &str) -> Result<Repository> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > NAME_MAX {
            return Err(invalid(format!(
                "Give the repository a name of at most {NAME_MAX} characters."
            )));
        }
        let taken = self.stored.list();
        if taken.iter().any(|r| r.name.eq_ignore_ascii_case(name)) {
            return Err(invalid(format!(
                "A repository named {name} already exists."
            )));
        }
        let used = taken
            .iter()
            .filter_map(|r| r.id.strip_prefix("added-")?.parse::<u64>().ok())
            .max();
        let number = self
            .stored
            .last_added
            .max(used.unwrap_or(0))
            .saturating_add(1);
        let id = format!("added-{number}");
        let repository = Repository {
            id,
            name: name.to_owned(),
            catalog_url: address(catalog)?,
            package_url: address(package)?,
            enabled: true,
            built_in: false,
        };
        let mut next = self.stored.clone();
        next.added.push(repository.clone());
        next.last_added = number;
        self.save(next)?;
        Ok(repository)
    }

    pub(super) fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        let repository = self.get(id)?;
        let mut next = self.stored.clone();
        if repository.built_in {
            next.enabled.insert(repository.id, enabled);
        } else {
            for r in next.added.iter_mut().filter(|r| r.id == id) {
                r.enabled = enabled;
            }
        }
        self.save(next)
    }

    pub(super) fn remove(&mut self, id: &str) -> Result<()> {
        if self.get(id)?.built_in {
            return Err(invalid(
                "This repository comes with the app. It can be turned off instead.",
            ));
        }
        let mut next = self.stored.clone();
        next.added.retain(|r| r.id != id);
        next.origins.retain(|_, from| from != id);
        self.save(next)
    }
}
