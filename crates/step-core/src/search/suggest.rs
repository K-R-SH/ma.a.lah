//! The Word search's suggestions, with how many verses of the chosen Bible each one has.

use std::collections::HashSet;

use super::index;
use super::query::{matching, Sought};
use super::{Match, Search};
use crate::count::count;
use crate::error::Result;
use crate::library::Library;
use crate::study::words::matching_words;
use crate::study::{StrongsNumber, WordLanguage, WordRow, WordSuggestions};

impl Search {
    /// The words that match `text`, at most `limit` a group. The counts are of verses in `module`
    /// and are left out while its index is being built, which this queues, and for a Bible without
    /// Strong's data.
    pub fn suggest_words(
        &self,
        library: &Library,
        text: &str,
        language: WordLanguage,
        module: &str,
        limit: u32,
    ) -> Result<WordSuggestions> {
        let mut suggestions = matching_words(text, language, limit);
        if suggestions.groups.is_empty() {
            return Ok(suggestions);
        }
        library.handle(module)?;
        let Some((dir, meta)) = self.finished(module)? else {
            // A failed build is named by the search itself; the words are still worth listing.
            if self.failure(module).is_none() {
                self.ensure_index(module, true)?;
            }
            return Ok(suggestions);
        };
        if meta.words_with_strongs == 0 {
            return Ok(suggestions);
        }
        // A damaged index is rebuilt by the search itself; here only the counts are lost.
        let Ok((index, fields)) = index::open(&dir) else {
            return Ok(suggestions);
        };
        for row in suggestions.groups.iter_mut().flat_map(|g| &mut g.rows) {
            row.verses = verses(row, |sought| {
                let query = sought.queries(fields)?.0;
                Ok(count(matching(&index, query.as_ref())?.len()))
            })
            .ok();
        }
        Ok(suggestions)
    }
}

/// How many verses have any of a row's forms.
fn verses(row: &WordRow, found: impl Fn(&Sought) -> Result<u32>) -> Result<u32> {
    let numbers: HashSet<_> = row
        .forms
        .iter()
        .filter_map(|f| StrongsNumber::parse(&f.number))
        .collect();
    found(&Sought::Strongs(numbers.into_iter().collect(), Match::Any))
}
