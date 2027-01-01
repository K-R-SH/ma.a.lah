//! Loose transliteration, ported from STEP's `adaptTransliterationForQuerying`
//! (`StringConversionUtils`, `HebrewUtils`, `GreekUtils`; BSD-3, see `THIRD-PARTY-NOTICES.md`).

/// As many spellings of one typed word as STEP tries.
const MOST: usize = 512;

type Rule = (&'static str, &'static [&'static str]);

const HEBREW: &[Rule] = &[
    ("b", &["v"]),
    ("v", &["b", "w"]),
    ("w", &["v"]),
    ("h", &["ch", "chch"]),
    ("ch", &["h", "chch"]),
    ("j", &["y"]),
    ("x", &["h", "ch", "chch"]),
    ("+", &["t"]),
    ("$", &["s"]),
    ("s", &["sh", "ts", "shsh", "tsts"]),
    ("sh", &["shsh"]),
    ("gh", &["g"]),
    ("kh", &["k"]),
    ("k", &["kh"]),
    ("dh", &["d"]),
    ("th", &["t"]),
    ("ph", &["p"]),
    ("p", &["ph"]),
    ("tz", &["ts", "tsts"]),
    ("y", &[""]),
    ("a", &[""]),
    ("e", &[""]),
    ("é", &["e"]),
];

const GREEK: &[Rule] = &[
    ("gg", &["ng"]),
    ("gk", &["nk"]),
    ("gch", &["nch"]),
    ("q", &["th"]),
    ("c", &["x"]),
    ("x", &["ch"]),
    ("ph", &["f"]),
    ("y", &["ps"]),
    ("ow", &["ō"]),
    ("w", &["ō"]),
    ("oo", &["ō"]),
    ("o", &["ō"]),
    ("mb", &["mp"]),
    ("nd", &["nt"]),
    ("rh", &["r"]),
    ("e", &["ē"]),
    ("é", &["ē"]),
    ("h", &["ē"]),
];

/// A transliteration without its marks. Hebrew also loses doubled letters; Greek loses a leading
/// breathing.
pub(crate) fn unmarked(text: &str, greek: bool) -> String {
    if greek {
        return text.strip_prefix('h').unwrap_or(text).to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut last = None;
    for c in text.chars() {
        let c = match c {
            '.' | '-' | '\'' | '*' | '‘' | '’' => continue,
            'ḵ' => 'k',
            'ṭ' => 't',
            'ḥ' => 'h',
            'ḇ' => 'b',
            'é' => 'e',
            _ => c,
        };
        // STEP compares each letter as it was written with the last one kept, as written.
        if last != Some(c) {
            out.push(c);
            last = Some(c);
        }
    }
    out
}

/// Every spelling a typed transliteration may stand for, in STEP's order.
pub(crate) fn spellings(typed: &str, greek: bool) -> Vec<String> {
    let rules = if greek { GREEK } else { HEBREW };
    let text = unmarked(typed, greek);
    // Each spelling with how far into the typed word it has got, in bytes.
    let mut options = vec![(0, String::new())];
    for (at, c) in text.char_indices() {
        let rest = text.get(at..).unwrap_or_default();
        for (written, others) in rules {
            if !rest.starts_with(written) {
                continue;
            }
            let grown: Vec<_> = options
                .iter()
                .filter(|(next, _)| *next == at)
                .flat_map(|(_, so_far)| {
                    others
                        .iter()
                        .map(move |other| (at + written.len(), format!("{so_far}{other}")))
                })
                .collect();
            options.extend(grown);
        }
        for (next, so_far) in &mut options {
            if *next == at {
                so_far.push(c);
                *next += c.len_utf8();
            }
        }
        if options.len() > MOST * 10 {
            break;
        }
    }
    // The cut-off can leave only half-built spellings: what was typed is always one of them.
    let grown = options.into_iter().map(|(_, spelling)| spelling);
    let mut spellings: Vec<String> = grown
        .filter(|s| !s.is_empty() && *s != text)
        .take(MOST - 1)
        .collect();
    if !text.is_empty() {
        spellings.insert(0, text);
    }
    spellings
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// `translit-cases.tsv` is what STEP's Java gives for each word.
    #[test]
    fn spellings_are_steps() {
        let cases = include_str!("translit-cases.tsv");
        for line in cases.lines() {
            let mut cells = line.split('\t');
            let (language, typed, expected) = (cells.next(), cells.next(), cells.next());
            let typed = typed.unwrap();
            let expected: BTreeSet<&str> = expected.unwrap().split(' ').collect();
            let ours = spellings(typed, language == Some("g"));
            let ours: BTreeSet<&str> = ours.iter().map(String::as_str).collect();
            assert_eq!(ours, expected, "{typed}");
        }
        assert!(cases.lines().count() > 40);
    }
}
