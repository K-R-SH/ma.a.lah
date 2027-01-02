//! Study tools: Strong's numbers, lexicon entries, morphology and passage tables.

pub(crate) mod augmented;
pub mod grammar;
pub mod lexicon;
pub mod matched;
pub mod morphology;
pub mod passages;
pub mod step_lexicon;
pub mod strongs;
pub mod words;
pub mod xrefs;

pub use grammar::{
    Gender, Grammar, GrammarMark, GrammarStyle, GrammaticalNumber, GreekMood, GreekTense,
    HebrewForm, LineShape, StemGroup, Tint, Voice, Weight,
};
pub use lexicon::{LexiconEntry, LexiconSource, Piece};
pub use matched::Matched;
pub use morphology::{MorphPart, MorphRow, MorphRun, Morphology};
pub use passages::{related_passages, PassageTable, RelatedPassages};
pub use step_lexicon::{Run, Sense, STEP_LEXICON};
pub use strongs::{StrongsLanguage, StrongsNumber};
pub use words::{
    RelatedWord, WordDetail, WordForm, WordGroup, WordGroupKind, WordLanguage, WordRow,
    WordSuggestions,
};
pub use xrefs::{CrossReferences, PassageGroup, PassageRef, PassageText, PreviewVerse, TSK};
