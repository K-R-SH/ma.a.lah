//! The syntax of Words mode: quotes, `-`, `*` and `OR`.
//!
//! ```text
//! query  = clause+                 all clauses must hold
//! clause = "-"? alt
//! alt    = item ("OR" item)*       OR binds tighter than the space
//! item   = word | word-with-* | "quoted words"
//! ```
//!
//! What is not an operator is cut into words as the index is ([`tokens`]), so a query without
//! operators finds what it found before there were any.

use unicode_normalization::char::is_combining_mark;

use super::tokens::{fold, tokens};
use crate::error::{Error, ErrorCode, Result};

const QUOTES: [char; 3] = ['"', '“', '”'];
/// How many letters an item with a `*` needs, so that it does not match nearly every word.
const LETTERS: usize = 2;

/// One thing to find in a verse. The words in it are folded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Item {
    Word(String),
    /// A word with a `*`, as the parts around each `*`.
    Wild(Vec<String>),
    /// Two or more words, next to each other.
    Phrase(Vec<String>),
}

/// Items of which a verse needs one, or, when `excluded`, must have none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Clause {
    pub excluded: bool,
    pub any: Vec<Item>,
}

/// Whether a folded word fits the parts around the `*`s.
pub(crate) fn fits(parts: &[String], word: &str) -> bool {
    let [first, middle @ .., last] = parts else {
        return false;
    };
    let Some(mut rest) = word
        .strip_prefix(first.as_str())
        .and_then(|w| w.strip_suffix(last.as_str()))
    else {
        return false;
    };
    middle.iter().all(|part| match rest.find(part.as_str()) {
        Some(at) => {
            rest = &rest[at + part.len()..];
            true
        }
        None => false,
    })
}

/// What was typed between two spaces, or between quotes.
struct Typed {
    excluded: bool,
    quoted: bool,
    text: String,
}

/// Cut the query at spaces and quotes. A quote that is never closed ends with the query.
fn split(query: &str) -> Vec<Typed> {
    let mut out = Vec::new();
    let mut chars = query.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        let excluded = c == '-';
        if excluded {
            chars.next();
        }
        let quoted = chars.peek().is_some_and(|c| QUOTES.contains(c));
        let mut text = String::new();
        if quoted {
            chars.next();
            text.extend(chars.by_ref().take_while(|c| !QUOTES.contains(c)));
        } else {
            while let Some(c) = chars.next_if(|c| !c.is_whitespace() && !QUOTES.contains(c)) {
                text.push(c);
            }
        }
        out.push(Typed {
            excluded,
            quoted,
            text,
        });
    }
    out
}

fn bad(why: impl Into<String>) -> Error {
    Error::new(ErrorCode::BadQuery, why)
}

/// The words of a run that holds a `*`, with the `*`s left in them.
fn starred(text: &str) -> Vec<String> {
    let apostrophe = |c: char| c == '\'' || c == '’';
    fold(text)
        .split(|c: char| {
            !(c.is_alphanumeric() || is_combining_mark(c) || apostrophe(c) || c == '*')
        })
        .map(|w| w.trim_matches(apostrophe).to_owned())
        .filter(|w| !w.is_empty())
        .collect()
}

/// The items typed as one run: several when punctuation holds words together, as in `well-being`.
fn items(typed: &Typed) -> Result<Vec<Item>> {
    let starred_run = typed.text.contains('*');
    if typed.quoted && starred_run {
        return Err(bad(
            "* does not work inside quotes. Take away the quotes, or the *.",
        ));
    }
    if !starred_run {
        let words = tokens(&typed.text).into_iter().map(|w| w.folded);
        return Ok(words.map(Item::Word).collect());
    }
    starred(&typed.text)
        .into_iter()
        .map(|word| {
            if !word.contains('*') {
                return Ok(Item::Word(word));
            }
            if word.chars().filter(|c| c.is_alphanumeric()).count() < LETTERS {
                return Err(bad(
                    "* needs two letters beside it. It also does not work inside quotes.",
                ));
            }
            Ok(Item::Wild(word.split('*').map(str::to_owned).collect()))
        })
        .collect()
}

/// Words that have to stand together, as one item.
fn together(mut items: Vec<Item>) -> Vec<Item> {
    let words: Vec<String> = items
        .iter()
        .filter_map(|i| match i {
            Item::Word(w) => Some(w.clone()),
            _ => None,
        })
        .collect();
    if words.len() > 1 && words.len() == items.len() {
        items = vec![Item::Phrase(words)];
    }
    items
}

/// The clauses of a Words mode query; none when there is nothing to look for.
pub(crate) fn parse(query: &str) -> Result<Vec<Clause>> {
    let lonely =
        || bad("OR needs a word on each side. Write it between two words, as in faith OR hope.");
    let mut clauses: Vec<Clause> = Vec::new();
    let mut left_out = None;
    // An `OR` waiting for the word on its right.
    let mut either = false;
    // Whether the item before can stand on the left of an `OR`.
    let mut joinable = false;
    for typed in split(query) {
        let operator = !typed.quoted && !typed.excluded;
        if operator && typed.text == "AND" {
            continue;
        }
        if operator && typed.text == "OR" {
            if !joinable {
                return Err(lonely());
            }
            either = true;
            joinable = false;
            continue;
        }
        let mut found = items(&typed)?;
        if found.is_empty() {
            continue;
        }
        if typed.excluded && left_out.is_none() {
            left_out = Some(typed.text.clone());
        }
        if typed.quoted || typed.excluded || either {
            found = together(found);
        }
        joinable = true;
        if either {
            if typed.excluded {
                return Err(lonely());
            }
            if let Some(clause) = clauses.last_mut() {
                clause.any.append(&mut found);
            }
            either = false;
        } else {
            // Plain words held together by punctuation are each required, as without the syntax.
            for item in found {
                clauses.push(Clause {
                    excluded: typed.excluded,
                    any: vec![item],
                });
            }
        }
    }
    if either {
        return Err(lonely());
    }
    if let Some(word) = left_out {
        if clauses.iter().all(|c| c.excluded) {
            return Err(bad(format!(
                "Add a word to look for. -{word} only says what to leave out."
            )));
        }
    }
    Ok(clauses)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(w: &str) -> Item {
        Item::Word(w.to_owned())
    }
    fn phrase(w: &[&str]) -> Item {
        Item::Phrase(w.iter().map(|w| (*w).to_owned()).collect())
    }
    fn wild(w: &[&str]) -> Item {
        Item::Wild(w.iter().map(|w| (*w).to_owned()).collect())
    }
    fn need(any: &[Item]) -> Clause {
        Clause {
            excluded: false,
            any: any.to_vec(),
        }
    }
    fn not(any: &[Item]) -> Clause {
        Clause {
            excluded: true,
            any: any.to_vec(),
        }
    }
    fn read(q: &str) -> Vec<Clause> {
        parse(q).unwrap()
    }
    fn refusal(q: &str) -> String {
        let e = parse(q).unwrap_err();
        assert_eq!(e.code, ErrorCode::BadQuery, "{q}");
        e.message
    }

    #[test]
    fn plain_words_are_each_required() {
        assert_eq!(
            read("Born again"),
            [need(&[word("born")]), need(&[word("again")])]
        );
        assert_eq!(
            read("well-being"),
            [need(&[word("well")]), need(&[word("being")])]
        );
        assert_eq!(
            read("love and or"),
            [
                need(&[word("love")]),
                need(&[word("and")]),
                need(&[word("or")])
            ]
        );
        assert!(read(" ,; - \"\" AND ").is_empty());
    }

    #[test]
    fn quotes_make_a_phrase() {
        let born = phrase(&["born", "again"]);
        assert_eq!(
            read("\"born again\" water"),
            [need(std::slice::from_ref(&born)), need(&[word("water")])]
        );
        assert_eq!(read("“Born again”"), [need(std::slice::from_ref(&born))]);
        assert_eq!(read("\"born again"), [need(&[born])]);
        assert_eq!(read("\"OR\""), [need(&[word("or")])]);
    }

    #[test]
    fn a_hyphen_at_the_start_leaves_out() {
        assert_eq!(
            read("love -world"),
            [need(&[word("love")]), not(&[word("world")])]
        );
        assert_eq!(
            read("love -\"the world\" -well-being"),
            [
                need(&[word("love")]),
                not(&[phrase(&["the", "world"])]),
                not(&[phrase(&["well", "being"])]),
            ]
        );
    }

    #[test]
    fn or_binds_tighter_than_the_space() {
        let either = need(&[word("faith"), word("hope")]);
        assert_eq!(
            read("faith OR hope love"),
            [either.clone(), need(&[word("love")])]
        );
        assert_eq!(read("faith AND OR hope"), [either]);
        assert_eq!(
            read("-a OR b c"),
            [not(&[word("a"), word("b")]), need(&[word("c")])]
        );
    }

    #[test]
    fn a_star_stands_for_letters_and_folds() {
        assert_eq!(read("Lov*,"), [need(&[wild(&["lov", ""])])]);
        assert_eq!(read("*eth"), [need(&[wild(&["", "eth"])])]);
        assert_eq!(read("λόγ*"), [need(&[wild(&["λογ", ""])])]);
        assert_eq!(read("בְּרֵא*"), [need(&[wild(&["ברא", ""])])]);
    }

    #[test]
    fn parts_fit_in_order() {
        let parts = |p: &[&str]| p.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>();
        assert!(fits(&parts(&["lov", ""]), "lov"));
        assert!(fits(&parts(&["l", "v", "th"]), "loveth"));
        assert!(!fits(&parts(&["lo", "ov"]), "lov"));
        assert!(!fits(&parts(&["", "x", ""]), "love"));
    }

    #[test]
    fn what_cannot_be_read_says_why() {
        assert!(refusal("-world").starts_with("Add a word to look for. -world "));
        for q in ["OR hope", "faith OR", "faith OR OR hope", "faith OR -hope"] {
            assert!(
                refusal(q).starts_with("OR needs a word on each side"),
                "{q}"
            );
        }
        for q in ["a*", "*", "love s*"] {
            assert!(refusal(q).starts_with("* needs two letters"), "{q}");
        }
        assert!(refusal("\"born agai*\"").starts_with("* does not work inside quotes"));
    }
}
