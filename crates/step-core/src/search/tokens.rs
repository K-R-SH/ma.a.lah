//! How a text is cut into words for search. The index, the query and the marking of results all use
//! [`tokens`], so they cannot drift apart.
//!
//! Words follow Unicode's word boundaries (UAX #29), and a maqaf (U+05BE) separates words. A word is
//! then folded: lower case, without the accents of Latin and Greek and without Hebrew points and
//! cantillation, and with the final sigma as a plain sigma. Marks of other scripts stay, because
//! there they are part of the letters.

use tantivy::tokenizer::{Token, TokenStream, Tokenizer};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

const MAQAF: char = '\u{5BE}';

/// The marks that folding removes: combining diacritics, and the Hebrew points and accents (the
/// punctuation in their block stays).
fn is_folded_mark(c: char) -> bool {
    matches!(c,
        '\u{300}'..='\u{36F}'
        | '\u{591}'..='\u{5BD}'
        | '\u{5BF}'
        | '\u{5C1}'..='\u{5C2}'
        | '\u{5C4}'..='\u{5C5}'
        | '\u{5C7}')
}

/// A word as the index holds it.
#[must_use]
pub fn fold(word: &str) -> String {
    word.to_lowercase()
        .nfd()
        .filter(|c| !is_folded_mark(*c))
        .nfc()
        .map(|c| if c == 'ς' { 'σ' } else { c })
        .collect()
}

/// A word of a text: where it stands (bytes) and how it is indexed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    pub start: usize,
    pub end: usize,
    pub folded: String,
}

/// The words of a text, in order.
#[must_use]
pub fn tokens(text: &str) -> Vec<Word> {
    let mut out = Vec::new();
    let mut base = 0;
    for piece in text.split(MAQAF) {
        for (at, word) in piece.unicode_word_indices() {
            let folded = fold(word);
            if !folded.is_empty() {
                out.push(Word {
                    start: base + at,
                    end: base + at + word.len(),
                    folded,
                });
            }
        }
        base += piece.len() + MAQAF.len_utf8();
    }
    out
}

/// [`tokens`] as Tantivy wants them.
#[derive(Clone, Default)]
pub(crate) struct FoldTokenizer {
    token: Token,
}

pub(crate) struct FoldStream<'a> {
    words: std::vec::IntoIter<Word>,
    token: &'a mut Token,
}

impl Tokenizer for FoldTokenizer {
    type TokenStream<'a> = FoldStream<'a>;

    fn token_stream<'a>(&'a mut self, text: &'a str) -> FoldStream<'a> {
        self.token.reset();
        FoldStream {
            words: tokens(text).into_iter(),
            token: &mut self.token,
        }
    }
}

impl TokenStream for FoldStream<'_> {
    fn advance(&mut self) -> bool {
        let Some(word) = self.words.next() else {
            return false;
        };
        self.token.position = self.token.position.wrapping_add(1);
        self.token.offset_from = word.start;
        self.token.offset_to = word.end;
        self.token.text = word.folded;
        true
    }

    fn token(&self) -> &Token {
        self.token
    }

    fn token_mut(&mut self) -> &mut Token {
        self.token
    }
}

#[cfg(test)]
mod tests {
    #![expect(clippy::string_slice, reason = "a test may panic")]

    use super::*;

    fn words(t: &str) -> Vec<String> {
        tokens(t).into_iter().map(|w| w.folded).collect()
    }

    #[test]
    fn latin_is_lower_cased_and_accents_fold() {
        assert_eq!(
            words("José said, “Born-again!”"),
            ["jose", "said", "born", "again"]
        );
        assert_eq!(words("God’s love*"), ["god’s", "love"]);
    }

    #[test]
    fn polytonic_greek_folds_to_plain_letters() {
        assert_eq!(words("Ἐν ἀρχῇ ἦν ὁ λόγος"), words("εν αρχη ην ο λογοσ"));
        assert_eq!(words("λόγος"), ["λογοσ"]);
    }

    #[test]
    fn hebrew_loses_points_and_accents_and_splits_at_the_maqaf() {
        assert_eq!(words("בְּרֵאשִׁ֖ית בָּרָ֣א"), ["בראשית", "ברא"]);
        assert_eq!(words("עַל־פְּנֵ֣י"), ["על", "פני"]);
        // the paseq is punctuation between words
        assert_eq!(words("אֱלֹהִ֑ים ׀ אֵ֥ת"), ["אלהים", "את"]);
    }

    #[test]
    fn marks_of_other_scripts_stay() {
        assert_eq!(words("हिन्दी"), ["हिन्दी"]);
        assert_eq!(words("كَتَبَ"), ["كَتَبَ"]);
    }

    #[test]
    fn places_point_into_the_text() {
        let t = "Ἐν ἀρχῇ עַל־פְּנֵי";
        for w in tokens(t) {
            assert_eq!(fold(&t[w.start..w.end]), w.folded);
        }
    }

    #[test]
    fn the_index_tokenizer_gives_the_same_words() {
        let t = "Ἐν ἀρχῇ, José עַל־פְּנֵי";
        let mut tokenizer = FoldTokenizer::default();
        let mut stream = tokenizer.token_stream(t);
        let mut got = Vec::new();
        while stream.advance() {
            got.push(stream.token().text.clone());
        }
        assert_eq!(got, words(t));
    }
}
