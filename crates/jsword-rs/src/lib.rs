//! `jsword-rs`: a Rust port of `JSword`'s SWORD module reading.
//!
//! The crate reads module files only through the [`storage::Storage`] trait, so it
//! has no dependency on a desktop filesystem, a window system or Tauri
//! (ADR 0001). Behaviour follows Java `JSword`, branch `jsword-stepbible-2026Q1`.
//!
//! Derived from `JSword` (LGPL-2.1-or-later). See `NOTICE` in the crate folder.

pub mod books;
pub mod compress;
pub mod conf;
pub mod error;
pub mod mapping;
pub mod module;
pub mod osis;
pub mod passage;
pub mod reference;
pub mod storage;
pub mod sword;
pub mod text;
pub mod thml;
mod thml_entities;
pub mod versification;
pub mod xml;

pub use error::{Error, Result};
pub use passage::Passage;
pub use reference::VerseKey;
