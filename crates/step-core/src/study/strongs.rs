//! Strong's numbers: one type for word study and for search.

use std::fmt;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The language a Strong's number belongs to (`G` or `H`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum StrongsLanguage {
    Greek,
    Hebrew,
}

impl StrongsLanguage {
    #[must_use]
    pub fn letter(self) -> char {
        match self {
            StrongsLanguage::Greek => 'G',
            StrongsLanguage::Hebrew => 'H',
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            StrongsLanguage::Greek => "Greek",
            StrongsLanguage::Hebrew => "Hebrew",
        }
    }
}

/// Numbers under which STEP tells people apart by the case of the letter (`H2148V`, `H2148v`).
const CASED: [u32; 3] = [2148, 4918, 5838];

/// A letter as it is kept: a capital, as STEP writes it, unless its case says who is meant.
fn letter(language: StrongsLanguage, number: u32, c: char) -> char {
    if language == StrongsLanguage::Hebrew && CASED.contains(&number) {
        c
    } else {
        c.to_ascii_uppercase()
    }
}

/// A Strong's number. Zero-padded forms are the same number (`H07225` is `H7225`), and an extended
/// Strong's letter (`H1234a`) is kept but does not change which lexicon entry is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StrongsNumber {
    pub language: StrongsLanguage,
    pub number: u32,
    pub suffix: Option<char>,
}

impl StrongsNumber {
    #[must_use]
    pub fn new(language: StrongsLanguage, number: u32) -> StrongsNumber {
        StrongsNumber {
            language,
            number,
            suffix: None,
        }
    }

    /// Read `G509`, `g0509`, `H07225`, `strong:G25` or `H1234a`. Anything else, and the number
    /// zero, is `None`.
    pub fn parse(text: &str) -> Option<StrongsNumber> {
        let t = text.trim();
        let t = match t.split_at_checked(7) {
            Some((p, rest)) if p.eq_ignore_ascii_case("strong:") => rest,
            _ => t,
        };
        let mut chars = t.chars();
        let language = match chars.next()? {
            'G' | 'g' => StrongsLanguage::Greek,
            'H' | 'h' => StrongsLanguage::Hebrew,
            _ => return None,
        };
        let rest = chars.as_str();
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 || digits > 6 {
            return None;
        }
        let (number, suffix) = rest.split_at_checked(digits)?;
        let number: u32 = number.parse().ok()?;
        let suffix = match suffix.chars().collect::<Vec<_>>().as_slice() {
            [] => None,
            [c] if c.is_ascii_alphabetic() => Some(letter(language, number, *c)),
            _ => return None,
        };
        (number > 0).then_some(StrongsNumber {
            language,
            number,
            suffix,
        })
    }

    /// The same number without its extended letter: what a lexicon is keyed by.
    #[must_use]
    pub fn entry(self) -> StrongsNumber {
        StrongsNumber {
            suffix: None,
            ..self
        }
    }

    /// The form a lexicon is asked for: `G509`.
    #[must_use]
    pub fn lexicon_key(self) -> String {
        format!("{}{}", self.language.letter(), self.number)
    }
}

impl fmt::Display for StrongsNumber {
    /// `G509`: the letter, the number without zeros and the extended letter if there is one.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.language.letter(), self.number)?;
        if let Some(c) = self.suffix {
            write!(f, "{c}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> Option<String> {
        StrongsNumber::parse(s).map(|x| x.to_string())
    }

    #[test]
    fn forms_of_one_number_are_equal() {
        for s in ["G509", "g0509", "G00509", "strong:G509", " STRONG:g509 "] {
            assert_eq!(n(s).as_deref(), Some("G509"), "{s}");
        }
        assert_eq!(n("H07225").as_deref(), Some("H7225"));
        assert_eq!(
            StrongsNumber::parse("H07225"),
            StrongsNumber::parse("H7225")
        );
        assert_ne!(StrongsNumber::parse("H25"), StrongsNumber::parse("G25"));
    }

    #[test]
    fn extended_letter_is_kept_but_not_in_the_entry() {
        let x = StrongsNumber::parse("H1234a").unwrap();
        assert_eq!(x.suffix, Some('A'));
        assert_eq!(x.to_string(), "H1234A");
        assert_eq!(x.entry().to_string(), "H1234");
        assert_eq!(x.lexicon_key(), "H1234");
        assert_eq!(StrongsNumber::parse("h1234A"), Some(x));
    }

    #[test]
    fn a_letters_case_is_kept_where_it_says_who_is_meant() {
        assert_eq!(n("H2148V").as_deref(), Some("H2148V"));
        assert_eq!(n("H2148v").as_deref(), Some("H2148v"));
        assert_eq!(n("G2148v").as_deref(), Some("G2148V"));
    }

    #[test]
    fn junk_is_not_a_number() {
        for s in [
            "", "G", "H0", "G000", "X12", "G12ab", "G1 2", "G-5", "strong:", "12", "G1234567", "Gé",
        ] {
            assert_eq!(StrongsNumber::parse(s), None, "{s:?}");
        }
    }

    #[test]
    fn language_names() {
        assert_eq!(StrongsLanguage::Greek.letter(), 'G');
        assert_eq!(StrongsLanguage::Hebrew.name(), "Hebrew");
    }
}
