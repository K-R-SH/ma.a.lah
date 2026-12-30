//! What the reader keeps: notes, bookmarks, highlights and the places visited, in
//! `<data>/user.db`. It never leaves the device except by [`UserData::export`], and none of it is
//! written to a log or an error message.

mod anchor;
mod store;
mod transfer;

pub use store::UserData;
pub use transfer::ImportCounts;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    Note,
    Bookmark,
    Highlight,
}

impl ItemKind {
    fn as_str(self) -> &'static str {
        match self {
            ItemKind::Note => "note",
            ItemKind::Bookmark => "bookmark",
            ItemKind::Highlight => "highlight",
        }
    }

    fn from_str(s: &str) -> Option<ItemKind> {
        [ItemKind::Note, ItemKind::Bookmark, ItemKind::Highlight]
            .into_iter()
            .find(|k| k.as_str() == s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum HighlightColour {
    Yellow,
    Green,
    Blue,
    Pink,
}

impl HighlightColour {
    fn as_str(self) -> &'static str {
        match self {
            HighlightColour::Yellow => "yellow",
            HighlightColour::Green => "green",
            HighlightColour::Blue => "blue",
            HighlightColour::Pink => "pink",
        }
    }

    fn from_str(s: &str) -> Option<HighlightColour> {
        [
            HighlightColour::Yellow,
            HighlightColour::Green,
            HighlightColour::Blue,
            HighlightColour::Pink,
        ]
        .into_iter()
        .find(|c| c.as_str() == s)
    }
}

/// Another passage the reader attached to an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ItemRef {
    pub v11n: String,
    /// `John.3.16` or `John.3.16-John.3.18`.
    pub osis: String,
}

/// A note, bookmark or highlight on a verse, or a note on several verses of one chapter.
///
/// The place is in the numbering of the Bible it was made on and is never rewritten.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    /// Empty for an item that has not been saved.
    #[serde(default)]
    pub id: String,
    pub kind: ItemKind,
    /// The Bible it was made on, to quote the verse.
    pub module: String,
    /// That Bible's numbering. Set by the core when the item is first saved.
    #[serde(default)]
    pub v11n: String,
    pub book: String,
    pub chapter: u32,
    pub verse: u32,
    pub end_verse: u32,
    /// The note's text. A bookmark may carry one too.
    #[serde(default)]
    pub text: String,
    /// Highlights only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub colour: Option<HighlightColour>,
    #[serde(default)]
    pub refs: Vec<ItemRef>,
    /// Milliseconds since 1970. Set by the core.
    #[serde(default)]
    #[ts(type = "number")]
    pub created: i64,
    #[serde(default)]
    #[ts(type = "number")]
    pub updated: i64,
}

/// What to list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ItemFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kind: Option<ItemKind>,
    /// Part of the user's own text, or a reference such as `Ps 51`.
    #[serde(default)]
    pub query: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HighlightMark {
    pub id: String,
    pub colour: HighlightColour,
}

/// What one verse of an open chapter carries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VerseMarks {
    pub verse: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bookmark: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub highlight: Option<HighlightMark>,
    /// Ids of the notes, oldest first.
    pub notes: Vec<String>,
}
