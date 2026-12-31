//! The database.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use jsword_rs::versification::Versification;
use jsword_rs::Passage;
use rusqlite::{params, Connection, Row};

use super::anchor::{item_in, kjva, kjva_range, place};
use super::{HighlightColour, HighlightMark, Item, ItemFilter, ItemKind, ItemRef, VerseMarks};
use crate::error::{Error, ErrorCode, Result};
use crate::library::Library;
use crate::reading::{check_place, Place};
use crate::search::tokens::tokens;
use crate::sync::Locked;

const FILE_NAME: &str = "user.db";
/// The version of the schema this build writes, kept in `user_version`.
const SCHEMA: i64 = 1;
const RECENT: u32 = 50;

const CREATE: &str = "
BEGIN;
CREATE TABLE item (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,
  module TEXT NOT NULL,
  v11n TEXT NOT NULL,
  book TEXT NOT NULL,
  chapter INTEGER NOT NULL,
  verse INTEGER NOT NULL,
  end_verse INTEGER NOT NULL,
  kjva_start INTEGER,
  kjva_end INTEGER,
  text TEXT NOT NULL,
  search_text TEXT NOT NULL,
  colour TEXT,
  created INTEGER NOT NULL,
  updated INTEGER NOT NULL
);
CREATE INDEX item_kjva ON item (kjva_start);
CREATE TABLE note_ref (
  item_id TEXT NOT NULL REFERENCES item (id) ON DELETE CASCADE,
  position INTEGER NOT NULL,
  v11n TEXT NOT NULL,
  osis TEXT NOT NULL,
  PRIMARY KEY (item_id, position)
);
CREATE TABLE recent (
  v11n TEXT NOT NULL,
  book TEXT NOT NULL,
  chapter INTEGER NOT NULL,
  visited INTEGER NOT NULL,
  PRIMARY KEY (v11n, book, chapter)
);
PRAGMA user_version = 1;
COMMIT;";

const COLUMNS: &str =
    "id, kind, module, v11n, book, chapter, verse, end_verse, text, colour, created, updated";

/// The user's database. A database that cannot be opened does not stop the app: every call then
/// gives the reason.
pub struct UserData {
    db: Mutex<std::result::Result<Connection, Error>>,
    /// Said once to the user: a damaged database was put aside.
    notice: Option<String>,
}

/// A database failure. The message of SQLite names tables and files, never what a row holds.
#[expect(clippy::needless_pass_by_value, reason = "passed to `map_err`")]
pub(super) fn db_err(e: rusqlite::Error) -> Error {
    Error::new(
        ErrorCode::UserData,
        format!("Your notes and bookmarks could not be read or saved: {e}"),
    )
}

pub(super) fn invalid(what: impl Into<String>) -> Error {
    Error::new(ErrorCode::InvalidItem, what)
}

pub(super) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Whether an item is on a passage named as `query`, read in KJVA or in the item's own
/// numbering: the reference a list shows for it is its own.
fn on_passage(item: &Item, query: &str) -> bool {
    let holds = |v11n: &'static Versification, verses: &[(&str, u32, u32)]| {
        Passage::parse(v11n, query).is_ok_and(|p| {
            verses
                .iter()
                .any(|&(b, c, v)| p.contains_ordinal(v11n.ordinal(b, c, v)))
        })
    };
    holds(kjva(), &item_in(item, kjva()))
        || Versification::by_name(&item.v11n).is_some_and(|own| {
            let verses: Vec<_> = (item.verse..=item.end_verse)
                .map(|v| (item.book.as_str(), item.chapter, v))
                .collect();
            holds(own, &verses)
        })
}

/// The words of a text as a search compares them.
fn folded(text: &str) -> String {
    let words: Vec<String> = tokens(text).into_iter().map(|w| w.folded).collect();
    words.join(" ")
}

enum Failure {
    /// Not a database, or a broken one.
    Damaged,
    Other(Error),
}

impl From<rusqlite::Error> for Failure {
    fn from(e: rusqlite::Error) -> Failure {
        use rusqlite::ErrorCode as Sql;
        // A damaged header can get this answer, which has no code of its own.
        let unsupported = matches!(
            &e,
            rusqlite::Error::SqliteFailure(_, Some(m)) if m.contains("unsupported file format")
        );
        match e.sqlite_error_code() {
            Some(Sql::DatabaseCorrupt | Sql::NotADatabase) => Failure::Damaged,
            _ if unsupported => Failure::Damaged,
            _ => Failure::Other(db_err(e)),
        }
    }
}

fn connect(path: &Path) -> std::result::Result<Connection, Failure> {
    let db = Connection::open(path)?;
    db.execute_batch("PRAGMA foreign_keys = ON; PRAGMA synchronous = FULL;")?;
    let check: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
    if check != "ok" {
        return Err(Failure::Damaged);
    }
    let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    match version {
        0 => db.execute_batch(CREATE)?,
        SCHEMA => {}
        _ => {
            return Err(Failure::Other(Error::new(
                ErrorCode::UserData,
                "Your notes and bookmarks were saved by a newer version of the app. \
                 Update the app to see them.",
            )))
        }
    }
    Ok(db)
}

/// Rename a damaged database and its journal, so that nothing writes over them.
fn put_aside(path: &Path) -> std::io::Result<PathBuf> {
    let aside = path.with_file_name(format!("{FILE_NAME}.damaged-{}", now()));
    std::fs::rename(path, &aside)?;
    for suffix in ["-journal", "-wal", "-shm"] {
        let side = |p: &Path| PathBuf::from(format!("{}{suffix}", p.display()));
        if side(path).exists() {
            std::fs::rename(side(path), side(&aside))?;
        }
    }
    Ok(aside)
}

fn row_item(r: &Row<'_>) -> rusqlite::Result<Item> {
    let kind: String = r.get(1)?;
    let colour: Option<String> = r.get(9)?;
    Ok(Item {
        id: r.get(0)?,
        // Only this build's own kinds are stored.
        kind: ItemKind::from_str(&kind).unwrap_or(ItemKind::Note),
        module: r.get(2)?,
        v11n: r.get(3)?,
        book: r.get(4)?,
        chapter: r.get(5)?,
        verse: r.get(6)?,
        end_verse: r.get(7)?,
        text: r.get(8)?,
        colour: colour.as_deref().and_then(HighlightColour::from_str),
        refs: Vec::new(),
        created: r.get(10)?,
        updated: r.get(11)?,
    })
}

fn with_refs(db: &Connection, mut items: Vec<Item>) -> rusqlite::Result<Vec<Item>> {
    let mut read =
        db.prepare_cached("SELECT v11n, osis FROM note_ref WHERE item_id = ?1 ORDER BY position")?;
    for item in &mut items {
        item.refs = read
            .query_map([&item.id], |r| {
                Ok(ItemRef {
                    v11n: r.get(0)?,
                    osis: r.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(items)
}

/// The items a `WHERE` clause picks, in the order it asks for.
pub(super) fn select(
    db: &Connection,
    rest: &str,
    values: impl rusqlite::Params,
) -> rusqlite::Result<Vec<Item>> {
    let items = db
        .prepare(&format!("SELECT {COLUMNS} FROM item {rest}"))?
        .query_map(values, row_item)?
        .collect::<rusqlite::Result<_>>()?;
    with_refs(db, items)
}

pub(super) fn find(db: &Connection, id: &str) -> rusqlite::Result<Option<Item>> {
    Ok(select(db, "WHERE id = ?1", [id])?.into_iter().next())
}

/// Check an item that carries its own numbering: one being restored or imported.
pub(super) fn check(item: &Item) -> Result<&'static Versification> {
    let v11n = Versification::by_name(&item.v11n)
        .ok_or_else(|| invalid("The item's numbering is not one the app knows."))?;
    let exists = v11n.contains_book(&item.book)
        && item.chapter >= 1
        && item.chapter <= v11n.last_chapter(&item.book)
        && item.verse >= 1
        && item.verse <= item.end_verse
        && item.end_verse <= v11n.last_verse(&item.book, item.chapter);
    if !exists {
        return Err(invalid("The verse of the item does not exist."));
    }
    if item.kind != ItemKind::Note && item.verse != item.end_verse {
        return Err(invalid("A bookmark or highlight is on one verse."));
    }
    if (item.kind == ItemKind::Highlight) != item.colour.is_some() {
        return Err(invalid(
            "A highlight has a colour, and nothing else has one.",
        ));
    }
    if item
        .refs
        .iter()
        .any(|r| Versification::by_name(&r.v11n).is_none() || r.osis.is_empty())
    {
        return Err(invalid("A reference of the item cannot be read."));
    }
    Ok(v11n)
}

/// The other bookmarks or highlights on the verse of `item`, which is in `v11n`.
fn marks_on(
    db: &Connection,
    item: &Item,
    v11n: &'static Versification,
) -> rusqlite::Result<Vec<Item>> {
    if item.kind == ItemKind::Note {
        return Ok(Vec::new());
    }
    let range = kjva_range(v11n, &item.book, item.chapter, (item.verse, item.verse));
    let mut same = select(
        db,
        "WHERE kind = ?1 AND id <> ?2
         AND ((v11n = ?3 AND book = ?4 AND chapter = ?5) OR (kjva_start <= ?7 AND kjva_end >= ?6))",
        params![
            item.kind.as_str(),
            item.id,
            item.v11n,
            item.book,
            item.chapter,
            range.map(|r| r.0),
            range.map(|r| r.1)
        ],
    )?;
    // Either mark's verse, read in the other's numbering, can be the one they share: a Hebrew
    // psalm title stands on verse 1 of an English Bible, which is verse 3 in Hebrew.
    let stands_on = |one: &Item, numbering, other: &Item| {
        item_in(one, numbering)
            .iter()
            .any(|&(b, c, v)| (b, c, v) == (other.book.as_str(), other.chapter, other.verse))
    };
    same.retain(|other| {
        stands_on(other, v11n, item)
            || Versification::by_name(&other.v11n)
                .is_some_and(|theirs| stands_on(item, theirs, other))
    });
    Ok(same)
}

/// Whether the verse of a mark already has a newer one.
pub(super) fn newer_mark(db: &Connection, item: &Item) -> Result<bool> {
    let v11n = check(item)?;
    let others = marks_on(db, item, v11n).map_err(db_err)?;
    Ok(others.iter().any(|o| o.updated > item.updated))
}

/// Write an item, new or not, and then keep a verse to one bookmark and one highlight.
pub(super) fn write(db: &Connection, item: &Item) -> Result<()> {
    let v11n = check(item)?;
    let verses = (item.verse, item.end_verse);
    let range = kjva_range(v11n, &item.book, item.chapter, verses);
    for other in marks_on(db, item, v11n).map_err(db_err)? {
        db.execute("DELETE FROM item WHERE id = ?1", [&other.id])
            .map_err(db_err)?;
    }
    db.execute(
        "INSERT OR REPLACE INTO item (id, kind, module, v11n, book, chapter, verse, end_verse,
           kjva_start, kjva_end, text, search_text, colour, created, updated)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            item.id,
            item.kind.as_str(),
            item.module,
            item.v11n,
            item.book,
            item.chapter,
            item.verse,
            item.end_verse,
            range.map(|r| r.0),
            range.map(|r| r.1),
            item.text,
            folded(&item.text),
            item.colour.map(HighlightColour::as_str),
            item.created,
            item.updated
        ],
    )
    .map_err(db_err)?;
    // `OR REPLACE` removed the old row, and its references with it.
    for (position, r) in item.refs.iter().enumerate() {
        db.execute(
            "INSERT INTO note_ref (item_id, position, v11n, osis) VALUES (?1, ?2, ?3, ?4)",
            params![
                item.id,
                i64::try_from(position).unwrap_or(i64::MAX),
                r.v11n,
                r.osis
            ],
        )
        .map_err(db_err)?;
    }
    Ok(())
}

impl UserData {
    /// Open `<data>/user.db`, making it if there is none. A damaged file is renamed, a new one is
    /// started and [`UserData::notice`] says so.
    #[must_use]
    pub fn open(data_dir: &Path) -> UserData {
        let path = data_dir.join(FILE_NAME);
        let io = |e| Error::io("open your notes and bookmarks", e);
        let mut notice = None;
        let db = std::fs::create_dir_all(data_dir)
            .map_err(io)
            .and_then(|()| match connect(&path) {
                Ok(db) => Ok(db),
                Err(Failure::Other(e)) => Err(e),
                Err(Failure::Damaged) => {
                    let aside = put_aside(&path).map_err(io)?;
                    notice = Some(format!(
                        "Your notes and bookmarks could not be read. The damaged file is kept \
                         as {}.",
                        aside.display()
                    ));
                    connect(&path).map_err(|f| match f {
                        Failure::Other(e) => e,
                        Failure::Damaged => {
                            Error::new(ErrorCode::UserData, "A new database cannot be read.")
                        }
                    })
                }
            });
        UserData {
            db: Mutex::new(db),
            notice,
        }
    }

    #[must_use]
    pub fn notice(&self) -> Option<String> {
        self.notice.clone()
    }

    pub(super) fn db(&self) -> Result<MutexGuard<'_, std::result::Result<Connection, Error>>> {
        let guard = self.db.locked();
        match &*guard {
            Ok(_) => Ok(guard),
            Err(e) => Err(e.clone()),
        }
    }

    /// Run `work` in one transaction: all of it is saved, or none.
    pub(super) fn transaction<T>(&self, work: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        let mut guard = self.db()?;
        let db = guard.as_mut().map_err(|e| e.clone())?;
        let tx = db.transaction().map_err(db_err)?;
        let out = work(&tx)?;
        tx.commit().map_err(db_err)?;
        Ok(out)
    }

    /// Save an item and return it as stored.
    ///
    /// - With no id it is new, on a verse of `item.module`.
    /// - With the id of a stored item, its text, colour and references are replaced; it stays on
    ///   its verse.
    /// - With an id that is not stored, it is one that was deleted: it comes back as it was.
    pub fn save(&self, library: &Library, item: Item) -> Result<Item> {
        // Opened before the database is locked.
        let numbering = if item.id.is_empty() {
            Some(library.handle(&item.module)?.v11n().name.clone())
        } else {
            None
        };
        self.transaction(|db| {
            let mut next = item;
            if let Some(v11n) = numbering {
                next.id = db
                    .query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))
                    .map_err(db_err)?;
                next.v11n = v11n;
                next.created = now();
                next.updated = next.created;
            } else if let Some(stored) = find(db, &next.id).map_err(db_err)? {
                next = Item {
                    text: next.text,
                    colour: next.colour,
                    refs: next.refs,
                    updated: now(),
                    ..stored
                };
            }
            // A reference added on the screen is in the item's own numbering, which only the
            // core knows.
            for r in &mut next.refs {
                if r.v11n.is_empty() {
                    r.v11n.clone_from(&next.v11n);
                }
            }
            write(db, &next)?;
            Ok(next)
        })
    }

    pub fn get(&self, id: &str) -> Result<Item> {
        let guard = self.db()?;
        let db = guard.as_ref().map_err(Clone::clone)?;
        find(db, id)
            .map_err(db_err)?
            .ok_or_else(|| Error::new(ErrorCode::ItemNotFound, "That item is no longer there."))
    }

    /// Delete an item and return it, so that saving it again undoes this.
    pub fn delete(&self, id: &str) -> Result<Item> {
        let item = self.get(id)?;
        self.transaction(|db| {
            db.execute("DELETE FROM item WHERE id = ?1", [id])
                .map_err(db_err)
        })?;
        Ok(item)
    }

    /// Items, the newest change first. A query matches part of the user's text, ignoring case and
    /// accents, or names a passage the item is on.
    pub fn list(&self, filter: &ItemFilter) -> Result<Vec<Item>> {
        let guard = self.db()?;
        let db = guard.as_ref().map_err(Clone::clone)?;
        let kind = filter.kind.map(ItemKind::as_str);
        let words = folded(&filter.query);
        let mut items = select(
            db,
            "WHERE ?1 IS NULL OR kind = ?1 ORDER BY updated DESC, created DESC, id",
            [kind],
        )
        .map_err(db_err)?;
        let query = filter.query.trim();
        if !query.is_empty() {
            items.retain(|item| {
                (!words.is_empty() && folded(&item.text).contains(&words))
                    || on_passage(item, query)
            });
        }
        Ok(items)
    }

    /// The marks of a chapter of `module`, one entry for each verse that has any, in order.
    pub fn chapter_marks(
        &self,
        library: &Library,
        module: &str,
        book: &str,
        chapter: u32,
    ) -> Result<Vec<VerseMarks>> {
        let h = library.handle(module)?;
        check_place(&h, book, chapter)?;
        let v11n = h.v11n();
        let last = v11n.last_verse(book, chapter);
        let range = kjva_range(v11n, book, chapter, (1, last));
        let items = {
            let guard = self.db()?;
            let db = guard.as_ref().map_err(Clone::clone)?;
            // The second half finds items KJVA has no counterpart for, in their own numbering.
            select(
                db,
                "WHERE (kjva_start <= ?5 AND kjva_end >= ?4)
                 OR (v11n = ?1 AND book = ?2 AND chapter = ?3)
                 ORDER BY created, id",
                params![
                    v11n.name,
                    book,
                    chapter,
                    range.map(|r| r.0),
                    range.map(|r| r.1)
                ],
            )
            .map_err(db_err)?
        };
        let mut marks: Vec<VerseMarks> = Vec::new();
        for item in items {
            for (b, c, verse) in item_in(&item, v11n) {
                if b != book || c != chapter {
                    continue;
                }
                let at = match marks.binary_search_by_key(&verse, |m| m.verse) {
                    Ok(i) => i,
                    Err(i) => {
                        marks.insert(
                            i,
                            VerseMarks {
                                verse,
                                ..VerseMarks::default()
                            },
                        );
                        i
                    }
                };
                let Some(mark) = marks.get_mut(at) else {
                    continue;
                };
                match (item.kind, item.colour) {
                    (ItemKind::Note, _) => mark.notes.push(item.id.clone()),
                    (ItemKind::Bookmark, _) => mark.bookmark = Some(item.id.clone()),
                    (ItemKind::Highlight, Some(colour)) => {
                        mark.highlight = Some(HighlightMark {
                            id: item.id.clone(),
                            colour,
                        });
                    }
                    (ItemKind::Highlight, None) => {}
                }
            }
        }
        Ok(marks)
    }

    /// Remember that a chapter of `module` was visited. The 50 newest are kept.
    pub fn record_place(&self, library: &Library, module: &str, at: &Place) -> Result<()> {
        let h = library.handle(module)?;
        check_place(&h, &at.book, at.chapter)?;
        let v11n = &h.v11n().name;
        self.transaction(|db| {
            // Two visits in one millisecond still have an order.
            db.execute(
                "INSERT OR REPLACE INTO recent (v11n, book, chapter, visited)
                 VALUES (?1, ?2, ?3, max(?4, (SELECT ifnull(max(visited), 0) + 1 FROM recent)))",
                params![v11n, at.book, at.chapter, now()],
            )
            .map_err(db_err)?;
            db.execute(
                "DELETE FROM recent WHERE rowid NOT IN
                 (SELECT rowid FROM recent ORDER BY visited DESC LIMIT ?1)",
                [RECENT],
            )
            .map_err(db_err)?;
            Ok(())
        })
    }

    /// The places visited, newest first and without repeats, in the numbering of `module`. A
    /// place it has no counterpart for is left out.
    pub fn recent_places(&self, library: &Library, module: &str) -> Result<Vec<Place>> {
        let target = library.handle(module)?.v11n();
        let stored: Vec<(String, String, u32)> = {
            let guard = self.db()?;
            let db = guard.as_ref().map_err(Clone::clone)?;
            let mut read = db
                .prepare("SELECT v11n, book, chapter FROM recent ORDER BY visited DESC")
                .map_err(db_err)?;
            let rows = read
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .map_err(db_err)?;
            rows.collect::<rusqlite::Result<_>>().map_err(db_err)?
        };
        let mut places: Vec<Place> = Vec::new();
        for (v11n, book, chapter) in stored {
            let Some(source) = Versification::by_name(&v11n) else {
                continue;
            };
            let Some(&(b, c, _)) = place(source, &book, chapter, (1, 1), target).first() else {
                continue;
            };
            let at = Place::chapter(b, c);
            if !places.contains(&at) {
                places.push(at);
            }
        }
        Ok(places)
    }
}
