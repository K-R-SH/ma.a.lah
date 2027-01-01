//! Search: one Tantivy index per Bible, built in the background, and the queries over it.
//!
//! The text that is searched is [`verse_text`], the words are [`tokens`], and both are the same for
//! indexing, querying and marking the results.

mod index;
mod merge;
mod query;
mod related;
mod service;
pub(crate) mod stem;
mod subjects;
mod suggest;
mod syntax;
mod text;
pub(crate) mod tokens;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use related::{VerseWord, VerseWords};
pub use service::Search;
pub(crate) use stem::language as stemmer_language;
pub use subjects::{BibleHeadings, SubjectEntry, SubjectHeading, SubjectResults, SubjectTopic};
pub use text::{verse_text, VerseText};
pub use tokens::{fold, tokens, Word};

use crate::error::Error;
use crate::reading::Place;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum SearchMode {
    /// Every word, anywhere in the verse.
    Words,
    /// The words next to each other, in order.
    Phrase,
    /// Every Strong's number.
    Strongs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Scope {
    All,
    OldTestament,
    NewTestament,
    /// A typed book or passage range: `John`, `Gen-Deut`, `Mt 5-7`.
    Range {
        text: String,
    },
}

/// The order of the results.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    /// The order of the module's verses.
    #[default]
    Bible,
    /// Best match first, ties in Bible order. Strong's searches stay in Bible order.
    Relevance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SearchQuery {
    /// The Bibles searched, as chosen: each on its own index, their verses then joined.
    pub modules: Vec<String>,
    pub mode: SearchMode,
    pub text: String,
    pub scope: Scope,
    #[serde(default)]
    pub sort: SortOrder,
    /// Plain words in Words mode also match their other forms, where the language has a stemmer.
    #[serde(default)]
    pub forms: bool,
    /// Whether a Strong's search wants a verse to have every number or any one of them.
    #[serde(default, rename = "match")]
    pub matching: Match,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Match {
    #[default]
    All,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Progress {
    pub done: u32,
    /// 0 while the build waits its turn.
    pub total: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SearchState {
    Ready,
    Building,
}

/// A stretch of a shown verse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Marked {
    pub text: String,
    /// The query matched it.
    pub marked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Hit {
    /// The verse: in the Bible's own numbering when one is searched, in the KJVA numbering that
    /// joins them when several are.
    pub key: Place,
    /// Each Bible that matched there, in the order chosen.
    pub texts: Vec<HitText>,
}

/// What one Bible has at a hit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct HitText {
    pub module: String,
    /// The verse in this Bible's own numbering.
    pub place: Place,
    pub text: Vec<Marked>,
}

/// A chosen Bible whose index is being built: its verses are not in the results yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct BuildingBible {
    pub module: String,
    pub progress: Progress,
}

/// A chosen Bible that could not be searched, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SkippedBible {
    pub module: String,
    pub reason: String,
}

/// A number the matched words carry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct StrongsMatch {
    pub number: String,
    /// In how many of the listed verses.
    pub count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub headword: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub transliteration: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchResults {
    /// `Building` when no chosen Bible has its index yet.
    pub state: SearchState,
    pub building: Vec<BuildingBible>,
    pub skipped: Vec<SkippedBible>,
    /// All the hits in the scope.
    pub total: u32,
    /// The requested page of them.
    pub hits: Vec<Hit>,
    /// Some Bible searched has Strong's numbers.
    pub has_strongs_data: bool,
    /// Words and phrase searches, first page only.
    pub strongs_matches: Vec<StrongsMatch>,
    /// Why there is nothing to search: the Bible lacks the testament.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub scope_note: Option<String>,
}

impl SearchResults {
    /// Nothing found, yet or at all.
    pub(super) fn empty() -> SearchResults {
        SearchResults {
            state: SearchState::Ready,
            building: Vec::new(),
            skipped: Vec::new(),
            total: 0,
            hits: Vec::new(),
            has_strongs_data: false,
            strongs_matches: Vec::new(),
            scope_note: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum IndexState {
    Ready,
    Building,
    NoIndex,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct IndexStatus {
    pub state: IndexState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub progress: Option<Progress>,
    /// Known once the index is built.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub has_strongs_data: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum CountScope {
    Ot,
    Nt,
    Both,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct StrongsCount {
    pub state: SearchState,
    pub count: u32,
    pub scope: CountScope,
}

/// What a build tells the shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IndexEvent {
    Progress {
        module: String,
        done: u32,
        total: u32,
    },
    Done {
        module: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<Error>,
    },
}
