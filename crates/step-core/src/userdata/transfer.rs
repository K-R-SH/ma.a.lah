//! The backup file: every item as JSON, with a version number.

use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::store::{check, find, select, write};
use super::{Item, UserData};
use crate::count::count;
use crate::error::{Error, ErrorCode, Result};

const FORMAT: &str = "ma.a.lah notes";
const VERSION: u32 = 1;
/// Far above what a person writes; keeps a wrong file from filling the memory.
const MAX_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct Backup {
    format: String,
    version: u32,
    items: Vec<Item>,
}

/// What an import did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportCounts {
    pub added: u32,
    pub updated: u32,
    /// Already there, the same or newer.
    pub unchanged: u32,
}

fn bad(why: &str) -> Error {
    Error::new(
        ErrorCode::BadBackup,
        format!("Nothing was imported: {why}."),
    )
}

fn read(path: &Path) -> Result<Vec<Item>> {
    let io = |e| Error::io("read the backup file", e);
    let mut text = Vec::new();
    std::fs::File::open(path)
        .map_err(io)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut text)
        .map_err(io)?;
    if text.len() as u64 > MAX_BYTES {
        return Err(bad("the file is too large to be a backup"));
    }
    // The parser's message can quote the file, so it is left out.
    let backup: Backup = serde_json::from_slice(&text)
        .map_err(|_e| bad("the file is not a backup of notes and bookmarks"))?;
    if backup.format != FORMAT {
        return Err(bad("the file is not a backup of notes and bookmarks"));
    }
    if backup.version != VERSION {
        return Err(bad("the file was made by a newer version of the app"));
    }
    let mut ids = HashSet::new();
    for item in &backup.items {
        if item.id.is_empty() || !ids.insert(&item.id) || check(item).is_err() {
            return Err(bad("the file holds an item that cannot be read"));
        }
    }
    Ok(backup.items)
}

impl UserData {
    /// Write every item to `path`. Returns how many. The file is replaced only when the new one
    /// is complete.
    pub fn export(&self, path: &Path) -> Result<u32> {
        let items = {
            let guard = self.db()?;
            let db = guard.as_ref().map_err(Clone::clone)?;
            select(db, "ORDER BY created, id", []).map_err(super::store::db_err)?
        };
        let count = count(items.len());
        let backup = Backup {
            format: FORMAT.into(),
            version: VERSION,
            items,
        };
        let io = |e| Error::io("write the backup file", e);
        let text = serde_json::to_vec_pretty(&backup)
            .map_err(std::io::Error::from)
            .map_err(io)?;
        let mut tmp = path.as_os_str().to_owned();
        tmp.push(".part");
        std::fs::write(&tmp, text).map_err(io)?;
        std::fs::rename(&tmp, path).map_err(io)?;
        Ok(count)
    }

    /// Add the items of a backup. Of two versions of an item the newer wins, and so does the
    /// newer of two bookmarks or highlights on one verse. A file that is not a backup changes
    /// nothing.
    pub fn import(&self, path: &Path) -> Result<ImportCounts> {
        let mut items = read(path)?;
        // The newer of two marks on one verse is written last.
        items.sort_by_key(|i| i.updated);
        self.transaction(|db| {
            let mut counts = ImportCounts::default();
            for item in &items {
                match find(db, &item.id).map_err(super::store::db_err)? {
                    Some(stored) if stored.updated >= item.updated => counts.unchanged += 1,
                    Some(_) => {
                        write(db, item)?;
                        counts.updated += 1;
                    }
                    None if super::store::newer_mark(db, item)? => counts.unchanged += 1,
                    None => {
                        write(db, item)?;
                        counts.added += 1;
                    }
                }
            }
            Ok(counts)
        })
    }
}
