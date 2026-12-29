//! Errors. Every error about module data names the module and the file.

use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A module file is missing, short or damaged.
    #[error("module {module}: file {file}: {message}")]
    Data {
        module: String,
        file: String,
        message: String,
    },
    /// The module needs a cipher key and none was supplied.
    #[error("module {module} needs a cipher key")]
    KeyNeeded { module: String },
    /// A dictionary key (or other entry key) was not found.
    #[error("module {module}: key not found: {key}")]
    KeyNotFound { module: String, key: String },
    /// The module is not supported (driver, compression, or similar).
    #[error("module {module}: unsupported: {what}")]
    Unsupported { module: String, what: String },
    /// A reference or key could not be parsed or is out of range.
    #[error("{0}")]
    NoSuchKey(String),
    /// A verse could not be mapped between versification systems. `JSword` fails the same way, for
    /// the one table entry whose range starts on a part of a verse.
    #[error("verse mapping: {0}")]
    Mapping(String),
    /// Reading from storage failed.
    #[error("storage: {path}: {source}")]
    Storage {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

impl Error {
    pub fn data(
        module: impl fmt::Display,
        file: impl fmt::Display,
        message: impl fmt::Display,
    ) -> Self {
        Error::Data {
            module: module.to_string(),
            file: file.to_string(),
            message: message.to_string(),
        }
    }
}
