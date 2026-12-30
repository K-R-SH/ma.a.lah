//! Other forms of a word: each word of a Bible in a language with a stemmer is also indexed by its
//! stem. The stemmer is given the word as written, in lower case, and the stem is folded as every
//! word is: folding first would take letters from some languages, such as the Russian й.

use std::cell::RefCell;

use tantivy::tokenizer::{Language, RawTokenizer, Stemmer, TextAnalyzer, TokenStream};

use super::tokens::{fold, tokens};

/// The stemmer for a module's `Lang`, when there is one. Ancient Greek (`grc`) and Hebrew have none.
pub(crate) fn language(code: &str) -> Option<Language> {
    let code = code.split(['-', '_']).next()?.to_ascii_lowercase();
    Some(match code.as_str() {
        "ar" | "ara" => Language::Arabic,
        "da" | "dan" => Language::Danish,
        "nl" | "nld" | "dut" => Language::Dutch,
        "en" | "eng" => Language::English,
        "fi" | "fin" => Language::Finnish,
        "fr" | "fra" | "fre" => Language::French,
        "de" | "deu" | "ger" => Language::German,
        "el" | "ell" | "gre" => Language::Greek,
        "hu" | "hun" => Language::Hungarian,
        "it" | "ita" => Language::Italian,
        "no" | "nb" | "nn" | "nor" | "nob" | "nno" => Language::Norwegian,
        "pt" | "por" => Language::Portuguese,
        "ro" | "ron" | "rum" => Language::Romanian,
        "ru" | "rus" => Language::Russian,
        "es" | "spa" => Language::Spanish,
        "sv" | "swe" => Language::Swedish,
        "ta" | "tam" => Language::Tamil,
        "tr" | "tur" => Language::Turkish,
        _ => return None,
    })
}

pub(crate) struct Stemming(RefCell<TextAnalyzer>);

impl Stemming {
    pub fn for_language(code: &str) -> Option<Stemming> {
        let stemmer = Stemmer::new(language(code)?);
        let analyzer = TextAnalyzer::builder(RawTokenizer::default())
            .filter(stemmer)
            .build();
        Some(Stemming(RefCell::new(analyzer)))
    }

    /// The folded stem of one word as written.
    pub fn stem(&self, word: &str) -> String {
        // The stemmers know the plain apostrophe only.
        let lower = word.to_lowercase().replace('’', "'");
        let mut analyzer = self.0.borrow_mut();
        let mut stream = analyzer.token_stream(&lower);
        match stream.next() {
            Some(token) => fold(&token.text),
            None => fold(&lower),
        }
    }

    /// The stems of a text, separated by spaces: what the index holds.
    pub fn stems(&self, text: &str) -> String {
        tokens(text)
            .iter()
            .filter_map(|w| Some(self.stem(text.get(w.start..w.end)?)))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forms_of_a_word_share_a_stem() {
        let english = Stemming::for_language("en-US").unwrap();
        for word in ["Love", "loved", "loves", "loving"] {
            assert_eq!(english.stem(word), "love", "{word}");
        }
        assert_eq!(english.stems("God’s loved."), "god love");
        let russian = Stemming::for_language("ru").unwrap();
        assert_eq!(russian.stem("добрый"), russian.stem("доброго"));
    }

    #[test]
    fn ancient_languages_have_no_stemmer() {
        for code in ["grc", "he", "hbo", "la"] {
            assert!(language(code).is_none(), "{code}");
        }
    }
}
