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

use super::stem::Stemming;
use super::tokens::{fold, tokens};
use crate::error::{Error, ErrorCode, Result};

const QUOTES: [char; 3] = ['"', '“', '”'];
/// How many letters an item with a `*` needs, so that it does not match nearly every word.
const LETTERS: usize = 2;
/// How long a `*` word may be: far longer than any word, far shorter than a pattern that does not
/// compile.
const LONGEST_STARRED: usize = 100;

/// One thing to find in a verse. The words in it are folded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Item {
    Word(String),
    /// A word that also matches its other forms: the word and its stem.
    Form(String, String),
    /// A word with a `*`, as the parts around each `*`.
    Wild(Vec<String>),
    /// Two or more words or `*` words, next to each other.
    Phrase(Vec<Item>),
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
    middle
        .iter()
        .all(|part| match rest.split_once(part.as_str()) {
            Some((_, after)) => {
                rest = after;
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
fn items(typed: &Typed, stemming: Option<&Stemming>) -> Result<Vec<Item>> {
    let starred_run = typed.text.contains('*');
    if typed.quoted && starred_run {
        return Err(bad(
            "* does not work inside quotes. Take away the quotes, or the *.",
        ));
    }
    if !starred_run {
        // Quoted words stay exact.
        let stemming = stemming.filter(|_| !typed.quoted);
        let words = tokens(&typed.text).into_iter().map(|w| match stemming {
            Some(s) => {
                let as_typed = typed.text.get(w.start..w.end).unwrap_or(&w.folded);
                let stem = s.stem(as_typed);
                Item::Form(w.folded, stem)
            }
            None => Item::Word(w.folded),
        });
        return Ok(words.collect());
    }
    starred(&typed.text)
        .into_iter()
        .map(|word| {
            if !word.contains('*') {
                return Ok(Item::Word(word));
            }
            if word.chars().count() > LONGEST_STARRED {
                return Err(bad("That * word is too long. Write a shorter part of it."));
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

/// What was typed, read as far as can be without its neighbours.
enum Token {
    Or,
    Run {
        excluded: bool,
        quoted: bool,
        text: String,
        items: Vec<Item>,
    },
}

/// The operators and the runs that hold something to find.
fn read(query: &str, stemming: Option<&Stemming>) -> Result<Vec<Token>> {
    let mut out = Vec::new();
    for typed in split(query) {
        let operator = !typed.quoted && !typed.excluded;
        if operator && typed.text == "AND" {
            continue;
        }
        if operator && typed.text == "OR" {
            out.push(Token::Or);
            continue;
        }
        let items = items(&typed, stemming)?;
        if !items.is_empty() {
            out.push(Token::Run {
                excluded: typed.excluded,
                quoted: typed.quoted,
                text: typed.text,
                items,
            });
        }
    }
    Ok(out)
}

/// The clauses of a Words mode query; none when there is nothing to look for.
/// With `stemming`, plain words match their other forms.
pub(crate) fn parse(query: &str, stemming: Option<&Stemming>) -> Result<Vec<Clause>> {
    let lonely =
        || bad("OR needs a word on each side. Write it between two words, as in faith OR hope.");
    let mut clauses: Vec<Clause> = Vec::new();
    let mut left_out = None;
    // An `OR` waiting for the word on its right.
    let mut either = false;
    // Whether the token before can stand on the left of an `OR`.
    let mut joinable = false;
    let mut tokens = read(query, stemming)?.into_iter().peekable();
    while let Some(token) = tokens.next() {
        let Token::Run {
            excluded,
            quoted,
            text,
            mut items,
        } = token
        else {
            if !joinable {
                return Err(lonely());
            }
            either = true;
            joinable = false;
            continue;
        };
        if either && excluded {
            return Err(bad(
                "OR cannot join a word that is left out. Give each its own -, without OR.",
            ));
        }
        if excluded && left_out.is_none() {
            left_out = Some(text);
        }
        // Words held together by punctuation stay together wherever one of them alone would
        // change what is asked. Plain required ones are each required, as without the syntax.
        let joined = matches!(tokens.peek(), Some(Token::Or));
        if items.len() > 1 && (quoted || excluded || either || joined) {
            // Words that must stand together are exact.
            let exact = items.into_iter().map(|item| match item {
                Item::Form(word, _) => Item::Word(word),
                other => other,
            });
            items = vec![Item::Phrase(exact.collect())];
        }
        joinable = true;
        match clauses.last_mut() {
            Some(clause) if either => clause.any.append(&mut items),
            _ => clauses.extend(items.into_iter().map(|item| Clause {
                excluded,
                any: vec![item],
            })),
        }
        either = false;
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
        Item::Phrase(w.iter().map(|w| word(w)).collect())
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
        parse(q, None).unwrap()
    }
    fn refusal(q: &str) -> String {
        let e = parse(q, None).unwrap_err();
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
        assert_eq!(read(" ,; - \"\" AND "), []);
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
    fn punctuation_holds_words_together_beside_or_and_with_a_star() {
        let well = phrase(&["well", "being"]);
        assert_eq!(
            read("love OR well-being"),
            [need(&[word("love"), well.clone()])]
        );
        assert_eq!(read("well-being OR love"), [need(&[well, word("love")])]);
        let starred = Item::Phrase(vec![word("well"), wild(&["bein", ""])]);
        assert_eq!(
            read("love -well-bein*")[1],
            not(std::slice::from_ref(&starred))
        );
        assert_eq!(read("love OR well-bein*"), [need(&[word("love"), starred])]);
    }

    #[test]
    fn only_plain_words_take_other_forms() {
        let english = Stemming::for_language("en").unwrap();
        let read = |q| parse(q, Some(&english)).unwrap();
        let form = |w: &str, s: &str| Item::Form(w.to_owned(), s.to_owned());
        assert_eq!(
            read("loved -worlds"),
            [
                need(&[form("loved", "love")]),
                not(&[form("worlds", "world")])
            ]
        );
        assert_eq!(read("\"loved\""), [need(&[word("loved")])]);
        assert_eq!(read("lov*"), [need(&[wild(&["lov", ""])])]);
        let held = phrase(&["well", "loved"]);
        assert_eq!(read("x -well-loved")[1], not(std::slice::from_ref(&held)));
    }

    #[test]
    fn what_cannot_be_read_says_why() {
        assert!(refusal("-world").starts_with("Add a word to look for. -world "));
        for q in ["OR hope", "faith OR", "faith OR OR hope"] {
            assert!(
                refusal(q).starts_with("OR needs a word on each side"),
                "{q}"
            );
        }
        assert!(refusal("earth -light OR -darkness").starts_with("OR cannot join"));
        assert!(refusal(&format!("{}*", "a".repeat(1000))).starts_with("That * word is too long"));
        for q in ["a*", "*", "love s*"] {
            assert!(refusal(q).starts_with("* needs two letters"), "{q}");
        }
        assert!(refusal("\"born agai*\"").starts_with("* does not work inside quotes"));
    }
}
