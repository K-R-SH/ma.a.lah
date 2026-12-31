//! The Word search's suggestions, with how many verses of the chosen Bible each one has.

use std::collections::HashSet;

use super::index;
use super::query::{matching, Sought};
use super::{Match, Search};
use crate::count::count;
use crate::error::Result;
use crate::library::Library;
use crate::study::words::{matching_words, word};
use crate::study::{StrongsNumber, WordDetail, WordForm, WordLanguage, WordRow, WordSuggestions};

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
        if !suggestions.groups.is_empty() {
            let rows = suggestions.groups.iter_mut().flat_map(|g| &mut g.rows);
            self.count_words(library, module, rows, false)?;
        }
        Ok(suggestions)
    }

    /// The word of a number with the verses of each form, or `None` when the list has no such
    /// number. `gloss` picks among names that share it.
    pub fn word(
        &self,
        library: &Library,
        number: &str,
        gloss: Option<&str>,
        module: &str,
    ) -> Result<Option<WordDetail>> {
        let number = StrongsNumber::parse(number).map(|n| n.entry().to_string());
        let mut found = number.and_then(|n| word(&n, gloss));
        if let Some(detail) = &mut found {
            self.count_words(library, module, std::iter::once(&mut detail.word), true)?;
        }
        Ok(found)
    }

    /// Puts the verse counts in the rows, and in each of their forms when `by_form` is set.
    fn count_words<'a>(
        &self,
        library: &Library,
        module: &str,
        rows: impl Iterator<Item = &'a mut WordRow>,
        by_form: bool,
    ) -> Result<()> {
        library.handle(module)?;
        let Some((dir, meta)) = self.finished(module)? else {
            // A failed build is named by the search itself; the words are still worth listing.
            if self.failure(module).is_none() {
                self.ensure_index(module, true)?;
            }
            return Ok(());
        };
        if meta.words_with_strongs == 0 {
            return Ok(());
        }
        // A damaged index is rebuilt by the search itself; here only the counts are lost.
        let Ok((index, fields)) = index::open(&dir) else {
            return Ok(());
        };
        let verses = |numbers: HashSet<StrongsNumber>| -> Option<u32> {
            let sought = Sought::Strongs(numbers.into_iter().collect(), Match::Any);
            let query = sought.queries(fields).ok()?.0;
            let found = matching(&index, query.as_ref()).ok()?;
            Some(count(found.len()))
        };
        for row in rows {
            let numbers = |f: &WordForm| StrongsNumber::parse(&f.number);
            row.verses = verses(row.forms.iter().filter_map(numbers).collect());
            if by_form {
                for form in &mut row.forms {
                    form.verses = verses(numbers(form).into_iter().collect());
                }
            }
        }
        Ok(())
    }
}
