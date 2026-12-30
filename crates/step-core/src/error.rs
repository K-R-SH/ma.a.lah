//! Errors that cross to the UI as `{ code, message }`. The code is stable; the message is for people.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub type Result<T> = std::result::Result<T, Error>;

/// A stable code the UI can switch on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// The text size is outside 14 to 28.
    InvalidTextSize,
    /// No installed module has this id.
    ModuleNotFound,
    /// The module is required by the app (the Strong's lexicons).
    RequiredModule,
    /// The module is the last Bible.
    LastBible,
    /// A file could not be read, written or removed.
    Io,
    /// A module could not be read.
    Module,
    /// `bundled.json` or a bundled module is missing, damaged or does not match its checksum.
    Bundled,
    /// The folder or archive chosen for import holds no module.
    NoModules,
    /// The archive is not a zip file, is damaged, or uses something the app does not read.
    BadArchive,
    /// An archive entry has a path that could write outside the module folder, or is a link.
    UnsafePath,
    /// The archive holds more than the import accepts.
    TooLarge,
    /// Text typed as a reference is not one, or names a chapter or verse the version lacks.
    InvalidReference,
    /// The version has no such book.
    NoSuchBook,
    /// A Bible is in a format the app cannot read yet, or its files are damaged.
    UnreadableModule,
    /// The module is locked and needs a key before it can be read.
    NeedsKey,
    /// No installed lexicon covers the language of a Strong's number.
    NoLexicon,
    /// The lexicon has no entry for the number, or the text is not a Strong's number.
    NoSuchEntry,
    /// The text of a search range is not a book or passage the Bible has.
    InvalidScope,
    /// A search by number got text that is not a Strong's number.
    BadStrongsNumber,
    /// A Words mode search breaks a rule of its syntax.
    BadQuery,
    /// A search index could not be built or read.
    IndexFailed,
    /// A module repository did not answer, or answered with an error.
    RepositoryUnreachable,
    /// A repository's module list is damaged or larger than the app accepts.
    BadCatalog,
    /// A repository's name or address cannot be used, or there is no such repository.
    InvalidRepository,
    /// Nothing is sent to a repository before the user has accepted the notice about it.
    NoticeRequired,
    /// A module could not be downloaded or put in place. The library is unchanged.
    DownloadFailed,
    /// A downloaded package does not hold exactly the module asked for.
    DownloadMismatch,
    /// The user cancelled the download.
    DownloadCancelled,
    /// Another download is running.
    Busy,
    /// A note, bookmark or highlight is not on a verse that exists, or cannot be read.
    InvalidItem,
    /// The note, bookmark or highlight is no longer there.
    ItemNotFound,
    /// The database of notes and bookmarks cannot be read or written.
    UserData,
    /// A file is not a backup of notes and bookmarks.
    BadBackup,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize, TS)]
#[ts(rename = "AppError")]
#[error("{message}")]
pub struct Error {
    pub code: ErrorCode,
    pub message: String,
}

impl Error {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Error {
        Error {
            code,
            message: message.into(),
        }
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "used as `map_err(|e| Error::io(.., e))`, which hands the error over"
    )]
    pub(crate) fn io(what: &str, e: std::io::Error) -> Error {
        Error::new(ErrorCode::Io, format!("{what}: {e}"))
    }
}
