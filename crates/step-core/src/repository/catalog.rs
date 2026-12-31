//! A repository's `mods.d.tar.gz`, which holds the conf file of every module it offers. It is
//! untrusted input: it is read in memory, within limits, and nothing is written under its names.

use crate::study::TSK;
use std::collections::BTreeMap;
use std::io::Read;

use flate2::read::GzDecoder;
use jsword_rs::conf::Conf;
use jsword_rs::module::ModuleInfo;
use jsword_rs::sword::{unreadable, Unreadable};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::version;
use crate::error::{Error, ErrorCode, Result};
use crate::library::{kind_of, ModuleKind};

/// The limits on a module list.
#[derive(Debug, Clone, Copy)]
pub(super) struct Limits {
    pub compressed: u64,
    pub unpacked: u64,
    pub entries: usize,
    /// One conf file. A larger one is left out: the largest of the default repositories is under
    /// 32 KiB, and parsing junk takes many times its size in memory.
    pub conf: u64,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            compressed: 20 * 1024 * 1024,
            unpacked: 100 * 1024 * 1024,
            entries: 20_000,
            conf: 256 * 1024,
        }
    }
}

/// Where a listed module stands for this library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum CatalogState {
    NotInstalled,
    Installed,
    UpdateAvailable,
    /// Cannot be used yet: it is locked.
    NeedsKey,
    /// Cannot be used yet: the app cannot read its format.
    UnreadableFormat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEntry {
    pub id: String,
    pub description: String,
    pub kind: ModuleKind,
    pub language: String,
    pub version: String,
    /// The conf `InstallSize`, when it has one.
    #[ts(type = "number | null")]
    pub size_bytes: Option<u64>,
    pub licence: Option<String>,
    pub state: CatalogState,
    /// The version on this device, when an update is offered.
    pub installed_version: Option<String>,
}

fn bad(why: impl std::fmt::Display) -> Error {
    Error::new(
        ErrorCode::BadCatalog,
        format!("The module list of this repository cannot be used: {why}."),
    )
}

/// A name that is safe as a file name and in an address.
fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-.+".contains(c))
}

/// Every module of the list whose conf file is usable, keyed and sorted by id.
pub(super) fn parse(bytes: &[u8], limits: Limits) -> Result<Vec<ModuleInfo>> {
    if bytes.len() as u64 > limits.compressed {
        return Err(bad("it is too large"));
    }
    // One byte past the limit, so reaching it can be told from ending on it.
    let mut archive = tar::Archive::new(GzDecoder::new(bytes).take(limits.unpacked + 1));
    let mut found = BTreeMap::new();
    let mut count = 0usize;
    for entry in archive.entries().map_err(bad)? {
        let mut entry = entry.map_err(bad)?;
        count += 1;
        if count > limits.entries {
            return Err(bad("it has too many entries"));
        }
        if entry.raw_file_position() + entry.size() > limits.unpacked {
            return Err(bad("it is too large once unpacked"));
        }
        if !entry.header().entry_type().is_file() || entry.size() > limits.conf {
            continue;
        }
        let path = String::from_utf8_lossy(&entry.path_bytes()).into_owned();
        let Some(internal) = path
            .rsplit('/')
            .next()
            .and_then(|name| name.strip_suffix(".conf"))
            .filter(|name| !name.starts_with("globals."))
        else {
            continue;
        };
        let mut text = Vec::new();
        entry.read_to_end(&mut text).map_err(bad)?;
        let mut conf = Conf::parse(internal, &text);
        conf.forget_extras();
        if plain_name(&conf.initials) {
            found.insert(
                conf.initials.clone(),
                ModuleInfo {
                    conf_path: format!("mods.d/{internal}.conf"),
                    conf,
                },
            );
        }
    }
    if found.is_empty() {
        return Err(bad("it lists no module"));
    }
    Ok(found.into_values().collect())
}

/// The Bibles and lexicons of a list, each with where it stands. `installed` maps the lower-case
/// id of every installed module to its id as spelled and its version. An update is offered only
/// under the same spelling, as what the app remembers about a module goes by it.
pub(super) fn entries(
    modules: &[ModuleInfo],
    installed: &BTreeMap<String, (String, String)>,
) -> Vec<CatalogEntry> {
    modules
        .iter()
        // Commentaries cannot be read yet; TSK is used for cross-references, and can be
        // fetched again once removed.
        .filter(|m| matches!(kind_of(m), ModuleKind::Bible | ModuleKind::Lexicon) || m.id() == TSK)
        .map(|m| {
            let id = m.id().to_owned();
            let version = m.conf.get("Version").unwrap_or(version::DEFAULT).to_owned();
            let state = match installed.get(&id.to_ascii_lowercase()) {
                Some((as_spelled, have))
                    if *as_spelled == id && version::compare(&version, have).is_gt() =>
                {
                    match unreadable(&m.conf) {
                        // A version the app could not read would only replace one it can.
                        None => CatalogState::UpdateAvailable,
                        Some(_) => CatalogState::Installed,
                    }
                }
                Some(_) => CatalogState::Installed,
                None => match unreadable(&m.conf) {
                    None => CatalogState::NotInstalled,
                    Some(Unreadable::NeedsKey) => CatalogState::NeedsKey,
                    Some(Unreadable::Format) => CatalogState::UnreadableFormat,
                },
            };
            CatalogEntry {
                description: m.conf.get("Description").unwrap_or(&id).to_owned(),
                kind: kind_of(m),
                language: m.conf.get("Lang").unwrap_or("en").to_owned(),
                size_bytes: m
                    .conf
                    .get("InstallSize")
                    .and_then(|s| s.trim().parse().ok()),
                licence: m.conf.get("DistributionLicense").map(str::to_owned),
                version,
                installed_version: installed
                    .get(&id.to_ascii_lowercase())
                    .filter(|_| state == CatalogState::UpdateAvailable)
                    .map(|(_, v)| v.clone()),
                state,
                id,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn gz(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut tar = tar::Builder::new(Vec::new());
        for (name, data) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_cksum();
            tar.append_data(&mut header, name, *data).unwrap();
        }
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&tar.into_inner().unwrap()).unwrap();
        gz.finish().unwrap()
    }

    #[test]
    fn a_list_over_a_limit_is_refused() {
        let conf: &[u8] = b"[A]\nModDrv=zText\n";
        let big = vec![b'x'; 8000];
        let bytes = gz(&[("mods.d/a.conf", conf), ("mods.d/big", &big)]);
        let ok = Limits::default();
        assert_eq!(parse(&bytes, ok).unwrap().len(), 1);
        for limits in [
            Limits {
                compressed: 10,
                ..ok
            },
            Limits {
                unpacked: 4000,
                ..ok
            },
            Limits { entries: 1, ..ok },
        ] {
            let e = parse(&bytes, limits).unwrap_err();
            assert_eq!(e.code, ErrorCode::BadCatalog);
        }
    }

    #[test]
    fn a_conf_of_junk_keeps_no_memory() {
        let mut junk = b"[A]\nModDrv=zText\n".to_vec();
        junk.extend(b"junk\n".repeat(1000));
        let mut huge = b"[B]\nModDrv=zText\n".to_vec();
        huge.extend(b"junk\n".repeat(100_000));
        let bytes = gz(&[("mods.d/a.conf", &junk), ("mods.d/b.conf", &huge)]);
        let found = parse(&bytes, Limits::default()).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].conf.warnings, Vec::<String>::new());
    }

    #[test]
    fn a_list_with_no_module_or_no_archive_is_refused() {
        for bytes in [gz(&[("readme.txt", b"hello")]), b"hello".to_vec()] {
            let e = parse(&bytes, Limits::default()).unwrap_err();
            assert_eq!(e.code, ErrorCode::BadCatalog);
        }
    }
}
