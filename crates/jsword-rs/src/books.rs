//! Books of the Bible and their English names, as in JSword's `BibleBook` and `BibleNames`.
//!
//! Only English names are built in for now. Other languages are a later change (the spec
//! lists reference parsing in other languages as out of scope for M1).

use std::collections::HashMap;
use std::sync::OnceLock;

/// OSIS id and "short book" flag (a book of one chapter), in JSword's `BibleBook` order.
pub const BOOKS: &[(&str, bool)] = &[
    ("Intro.Bible", false),
    ("Intro.OT", false),
    ("Gen", false),
    ("Exod", false),
    ("Lev", false),
    ("Num", false),
    ("Deut", false),
    ("Josh", false),
    ("Judg", false),
    ("Ruth", false),
    ("1Sam", false),
    ("2Sam", false),
    ("1Kgs", false),
    ("2Kgs", false),
    ("1Chr", false),
    ("2Chr", false),
    ("Ezra", false),
    ("Neh", false),
    ("Esth", false),
    ("Job", false),
    ("Ps", false),
    ("Prov", false),
    ("Eccl", false),
    ("Song", false),
    ("Isa", false),
    ("Jer", false),
    ("Lam", false),
    ("Ezek", false),
    ("Dan", false),
    ("Hos", false),
    ("Joel", false),
    ("Amos", false),
    ("Obad", true),
    ("Jonah", false),
    ("Mic", false),
    ("Nah", false),
    ("Hab", false),
    ("Zeph", false),
    ("Hag", false),
    ("Zech", false),
    ("Mal", false),
    ("Intro.NT", false),
    ("Matt", false),
    ("Mark", false),
    ("Luke", false),
    ("John", false),
    ("Acts", false),
    ("Rom", false),
    ("1Cor", false),
    ("2Cor", false),
    ("Gal", false),
    ("Eph", false),
    ("Phil", false),
    ("Col", false),
    ("1Thess", false),
    ("2Thess", false),
    ("1Tim", false),
    ("2Tim", false),
    ("Titus", false),
    ("Phlm", true),
    ("Heb", false),
    ("Jas", false),
    ("1Pet", false),
    ("2Pet", false),
    ("1John", false),
    ("2John", true),
    ("3John", true),
    ("Jude", true),
    ("Rev", false),
    ("Tob", false),
    ("Jdt", false),
    ("AddEsth", false),
    ("Wis", false),
    ("Sir", false),
    ("Bar", false),
    ("EpJer", true),
    ("PrAzar", true),
    ("Sus", true),
    ("Bel", true),
    ("1Macc", false),
    ("2Macc", false),
    ("3Macc", false),
    ("4Macc", false),
    ("PrMan", true),
    ("1Esd", false),
    ("2Esd", false),
    ("Ps151", false),
    ("Odes", false),
    ("PssSol", false),
    ("EpLao", false),
    ("3Esd", false),
    ("4Esd", false),
    ("5Esd", false),
    ("1En", false),
    ("Jub", false),
    ("4Bar", false),
    ("AscenIsa", false),
    ("PsJos", false),
    ("AposCon", false),
    ("1Clem", false),
    ("2Clem", false),
    ("3Cor", false),
    ("EpCorPaul", false),
    ("JosAsen", false),
    ("T12Patr", false),
    ("T12Patr.TAsh", false),
    ("T12Patr.TBenj", false),
    ("T12Patr.TDan", false),
    ("T12Patr.TGad", false),
    ("T12Patr.TIss", false),
    ("T12Patr.TJos", false),
    ("T12Patr.TJud", false),
    ("T12Patr.TLevi", false),
    ("T12Patr.TNaph", false),
    ("T12Patr.TReu", false),
    ("T12Patr.TSim", false),
    ("T12Patr.TZeb", false),
    ("2Bar", false),
    ("EpBar", false),
    ("Barn", false),
    ("Herm", false),
    ("Herm.Mand", false),
    ("Herm.Sim", false),
    ("Herm.Vis", false),
    ("AddDan", false),
    ("AddPs", false),
    ("EsthGr", false),
    ("1Meq", false),
    ("2Meq", false),
    ("3Meq", false),
    ("3Bar", false),
];

static NAMES: &str = include_str!("../data/BibleNames.properties");

/// JSword's `BookName.normalize`: drop dots and spaces, lower case.
pub fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '.' && *c != ' ')
        .collect::<String>()
        .to_lowercase()
}

/// The table's own copy of an OSIS id, so positions can hold `&'static str`.
#[expect(
    clippy::expect_used,
    reason = "an id the caller has already found in the table"
)]
pub fn static_osis(osis: &str) -> &'static str {
    BOOKS
        .iter()
        .find(|(o, _)| *o == osis)
        .map(|(o, _)| *o)
        .expect("book in the table")
}

pub fn is_short_book(osis: &str) -> bool {
    BOOKS.iter().any(|(o, s)| *o == osis && *s)
}

/// Canonical OSIS id for text such as `john`, `1 Cor`, or `Intro.OT` (JSword's `BibleBook.fromOSIS`).
pub fn from_osis(s: &str) -> Option<&'static str> {
    let n = normalize(s);
    BOOKS
        .iter()
        .find(|(o, _)| normalize(o) == n)
        .map(|(o, _)| *o)
}

struct BookName {
    osis: &'static str,
    long: String,
    short: String,
    norm_long: String,
    norm_short: String,
    alt: Vec<String>,
}

impl BookName {
    /// JSword's `BookName.match`, used for fuzzy lookups.
    fn fuzzy(&self, n: &str) -> bool {
        for a in &self.alt {
            if a.starts_with(n) || n.starts_with(a.as_str()) {
                return true;
            }
        }
        if self.norm_long.starts_with(n) {
            return true;
        }
        self.norm_short.starts_with(n)
            || (!self.norm_short.is_empty() && n.starts_with(&self.norm_short))
    }
}

struct Names {
    /// In JSword's order: New Testament, Old Testament, then the rest.
    ordered: Vec<BookName>,
    by_osis: HashMap<&'static str, usize>,
    /// Exact lookup tables in JSword's search order: (full, short, alt) for NT, OT, then the rest.
    groups: Vec<[HashMap<String, usize>; 3]>,
}

fn parse_properties(text: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for line in text.lines() {
        let l = line.trim_start();
        if l.is_empty() || l.starts_with('#') || l.starts_with('!') {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            m.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    m
}

fn names() -> &'static Names {
    static N: OnceLock<Names> = OnceLock::new();
    N.get_or_init(|| {
        let props = parse_properties(NAMES);
        #[expect(
            clippy::expect_used,
            reason = "only asked for the books of the table itself"
        )]
        let idx = |o: &str| {
            BOOKS
                .iter()
                .position(|(b, _)| *b == o)
                .expect("book in the table")
        };
        let (intro_ot, intro_nt) = (idx("Intro.OT"), idx("Intro.NT"));
        let (matt, rev, gen, mal) = (idx("Matt"), idx("Rev"), idx("Gen"), idx("Mal"));
        let _ = (intro_ot, intro_nt);
        let mut order: Vec<usize> = (matt..=rev).collect();
        order.extend(gen..=mal);
        order.extend([idx("Intro.Bible"), idx("Intro.OT"), idx("Intro.NT")]);
        order.extend(rev + 1..BOOKS.len());
        let mut ordered = Vec::new();
        let mut by_osis = HashMap::new();
        for &(osis, _) in order.iter().filter_map(|&bi| BOOKS.get(bi)) {
            let full = props
                .get(&format!("{osis}.Full"))
                .cloned()
                .unwrap_or_default();
            let mut short = props
                .get(&format!("{osis}.Short"))
                .cloned()
                .unwrap_or_default();
            if short.is_empty() {
                short = full.clone();
            }
            let alt_raw = normalize(
                props
                    .get(&format!("{osis}.Alt"))
                    .map(String::as_str)
                    .unwrap_or(""),
            );
            let alt = java_split_comma(&alt_raw);
            by_osis.insert(osis, ordered.len());
            ordered.push(BookName {
                osis,
                norm_long: normalize(&full),
                norm_short: normalize(&short),
                long: full,
                short,
                alt,
            });
        }
        let group_of = |bi: usize| -> usize {
            if bi >= matt && bi <= rev {
                0
            } else if bi >= gen && bi <= mal {
                1
            } else {
                2
            }
        };
        let mut groups: Vec<[HashMap<String, usize>; 3]> =
            vec![Default::default(), Default::default(), Default::default()];
        for (n, (&bi, name)) in order.iter().zip(&ordered).enumerate() {
            let Some([full, short, alt]) = groups.get_mut(group_of(bi)) else {
                continue;
            };
            full.insert(name.norm_long.clone(), n);
            short.insert(name.norm_short.clone(), n);
            for a in &name.alt {
                alt.insert(a.clone(), n);
            }
        }
        Names {
            ordered,
            by_osis,
            groups,
        }
    })
}

/// JSword's `StringUtil.split(str, ',')`: empty parts are dropped; one part gives the whole string.
fn java_split_comma(s: &str) -> Vec<String> {
    if s.is_empty() {
        return Vec::new();
    }
    let parts: Vec<&str> = s.split(',').filter(|p| !p.is_empty()).collect();
    if parts.len() == 1 {
        return vec![s.to_string()];
    }
    parts.into_iter().map(str::to_string).collect()
}

fn lookup(find: &str, fuzzy: bool) -> Option<&'static str> {
    let n = names();
    let m = normalize(find);
    // NT, OT, then the rest; within each, full, short, alternate names
    for g in &n.groups {
        for table in g {
            if let Some(book) = table.get(&m).and_then(|&i| n.ordered.get(i)) {
                return Some(book.osis);
            }
        }
    }
    if !fuzzy {
        return None;
    }
    n.ordered.iter().find(|b| b.fuzzy(&m)).map(|b| b.osis)
}

/// Find a book from text: an OSIS id, a full or short English name, or an abbreviation.
/// Mirrors `BibleNames.getBook`. Text with no letter never matches.
pub fn find_book(find: &str) -> Option<&'static str> {
    if !find.chars().any(char::is_alphabetic) {
        return None;
    }
    from_osis(find)
        .or_else(|| lookup(find, false))
        .or_else(|| lookup(find, true))
}

/// The name JSword prints by default (the full English name), for example `Genesis`.
pub fn preferred_name(osis: &str) -> &'static str {
    let n = names();
    n.by_osis
        .get(osis)
        .and_then(|&i| n.ordered.get(i))
        .map_or("", |b| b.long.as_str())
}

pub fn short_name(osis: &str) -> &'static str {
    let n = names();
    n.by_osis
        .get(osis)
        .and_then(|&i| n.ordered.get(i))
        .map_or("", |b| b.short.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_names_and_abbreviations() {
        assert_eq!(find_book("John"), Some("John"));
        assert_eq!(find_book("jn"), Some("John"));
        assert_eq!(find_book("1 Cor"), Some("1Cor"));
        assert_eq!(find_book("Revelation of John"), Some("Rev"));
        assert_eq!(find_book("3"), None);
        assert_eq!(preferred_name("Gen"), "Genesis");
    }
}
