//! Morphology: the codes a tagged word carries, expanded into labelled rows and a sentence.
//!
//! The tables are STEP's own (TEGMC for Greek, TEHMC for Hebrew and Aramaic, from STEPBible-Data,
//! CC BY 4.0), turned into `data/morphology-*.json` by `tools/morphology/build.py`. For a Hebrew
//! part that STEP's table lacks, the facts come from the Open Scriptures Hebrew Morphology
//! (`data/morphology-oshm.json`, CC BY 4.0), which has no sentence. A Greek code the
//! table lacks is looked up in an installed CrossWire Robinson module (`Feature = GreekParse`) if
//! there is one. A Hebrew code is split at `/` into the words that are written together, and a part
//! the table lacks keeps its raw code. Where the OSHB module and STEP write one thing in two ways,
//! the rule is listed at `hebrew_code`. The KJV tags an Old Testament verb with a number for its form
//! (`strongMorph:TH8804`); `data/morphology-verbs.json`, made by `tools/morphology/verb_numbers.py`,
//! gives the stem and form. Nothing is guessed.

use std::collections::HashMap;
use std::sync::OnceLock;

use jsword_rs::osis::{self, Document, Node};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::library::{kind_of, Library, ModuleKind};

/// The source line for the built-in tables, which the panel shows.
pub const TABLE_SOURCE: &str = "table";
/// STEP's tables, with Open Scriptures for a part they lack.
const OSHM_SOURCE: &str = "table+oshm";
/// The verb numbers, matched against the Open Scriptures Hebrew Bible.
const VERB_SOURCE: &str = "openscriptures";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct MorphRow {
    pub label: String,
    pub value: String,
}

/// A run of the sentence. `strong` marks the words STEP writes in capitals to stress them; they
/// are lower-cased here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct MorphRun {
    pub text: String,
    pub strong: bool,
}

/// One word of a code. A Hebrew code of several parts (`HR/Ncfsa`) has one of these for each.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MorphPart {
    /// `Prefix`, `Word` or `Suffix` for the parts of a joined Hebrew code, none otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label: Option<String>,
    pub rows: Vec<MorphRow>,
    /// One line: `Verb Imperfect Active Indicative 3rd Singular`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub summary: Option<String>,
    /// What the code means, in plain words. Empty when the source has none.
    pub sentence: Vec<MorphRun>,
    /// The code of a part the table lacks; the part then has no rows and no sentence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub unknown: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Morphology {
    #[serde(rename_all = "camelCase")]
    Expanded {
        /// The code as the word carries it.
        code: String,
        /// `robinson` or `oshm`.
        scheme: String,
        /// `table` for the built-in table, or the id of the module the expansion came from.
        source: String,
        parts: Vec<MorphPart>,
    },
    Unknown {
        code: String,
        reason: String,
    },
}

#[derive(Deserialize)]
struct Table {
    codes: HashMap<String, TableCode>,
}

#[derive(Deserialize)]
struct TableCode {
    fields: Vec<(String, String)>,
    summary: String,
    sentence: String,
}

#[expect(
    clippy::expect_used,
    reason = "the table is built into the crate, and tests read it"
)]
fn read_table(json: &str) -> HashMap<String, TableCode> {
    let t: Table =
        serde_json::from_str(json).expect("the tables are built by tools/morphology/build.py");
    t.codes
}

fn greek_table() -> &'static HashMap<String, TableCode> {
    static TABLE: OnceLock<HashMap<String, TableCode>> = OnceLock::new();
    TABLE.get_or_init(|| read_table(include_str!("../../data/morphology-greek.json")))
}

fn hebrew_table() -> &'static HashMap<String, TableCode> {
    static TABLE: OnceLock<HashMap<String, TableCode>> = OnceLock::new();
    TABLE.get_or_init(|| read_table(include_str!("../../data/morphology-hebrew.json")))
}

/// The sentence as runs, the words STEP writes in capitals marked and lower-cased.
pub(crate) fn sentence_runs(sentence: &str) -> Vec<MorphRun> {
    let mut runs: Vec<MorphRun> = Vec::new();
    let mut push = |text: String, strong: bool| {
        if text.is_empty() {
            return;
        }
        match runs.last_mut() {
            Some(last) if last.strong == strong => last.text.push_str(&text),
            _ => runs.push(MorphRun { text, strong }),
        }
    };
    for (i, word) in sentence.split_whitespace().enumerate() {
        if i > 0 {
            push(" ".to_owned(), false);
        }
        let core = word.trim_matches(|c: char| !c.is_alphabetic());
        let shout = core.chars().count() >= 2 && core.chars().all(char::is_uppercase);
        if shout {
            let (before, after) = word.split_once(core).unwrap_or(("", ""));
            push(before.to_owned(), false);
            push(core.to_lowercase(), true);
            push(after.to_owned(), false);
        } else {
            push(word.to_owned(), false);
        }
    }
    runs
}

/// Where a code comes from, by its prefix.
enum Scheme<'a> {
    Greek(&'a str),
    /// A number for the form of a Hebrew or Aramaic verb (`TH8804`).
    VerbNumber(&'a str),
    Hebrew(&'a str),
    Unknown(String),
}

fn scheme_of(code: &str) -> Scheme<'_> {
    if let Some((prefix, rest)) = code.split_once(':') {
        if !rest.is_empty() && prefix.chars().all(|c| c.is_ascii_alphabetic()) {
            return match prefix.to_ascii_lowercase().as_str() {
                "robinson" | "sb" => Scheme::Greek(rest),
                "strongsmorph" => Scheme::Unknown(
                    "This is a Strong's number for a verb form, not a parsing code.".to_owned(),
                ),
                "strongmorph" => Scheme::VerbNumber(rest),
                "oshm" => Scheme::Hebrew(rest),
                _ => Scheme::Unknown(format!(
                    "The code scheme {prefix:?} is not one the app knows."
                )),
            };
        }
    }
    if code.contains('-') || greek_table().contains_key(code) {
        Scheme::Greek(code)
    } else if looks_hebrew(code) {
        Scheme::Hebrew(code)
    } else {
        Scheme::Unknown("The code is not in the app's tables.".to_owned())
    }
}

/// A language letter (Hebrew or Aramaic) followed by the letter of a part of speech.
fn looks_hebrew(code: &str) -> bool {
    let mut chars = code.chars();
    matches!(chars.next(), Some('H' | 'A'))
        && matches!(
            chars.next(),
            Some('A' | 'C' | 'D' | 'N' | 'P' | 'R' | 'S' | 'T' | 'V')
        )
}

fn greek_from_table(code: &str) -> Option<MorphPart> {
    greek_table().get(code).map(part_of)
}

fn part_of(c: &TableCode) -> MorphPart {
    MorphPart {
        label: None,
        rows: c
            .fields
            .iter()
            .map(|(l, v)| MorphRow {
                label: l.clone(),
                value: v.clone(),
            })
            .collect(),
        summary: Some(c.summary.clone()).filter(|s| !s.is_empty()),
        sentence: sentence_runs(&c.sentence),
        unknown: None,
    }
}

#[derive(Deserialize)]
struct VerbForm {
    stem: String,
    form: String,
    language: Option<String>,
}

#[expect(
    clippy::expect_used,
    reason = "the table is built into the crate, and tests read it"
)]
/// `TH8804` as a part: a verb, its stem and its form. `None` for a number the table lacks.
fn verb_number_part(code: &str) -> Option<MorphPart> {
    #[derive(Deserialize)]
    struct Forms {
        codes: HashMap<String, VerbForm>,
    }
    static TABLE: OnceLock<HashMap<String, VerbForm>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let t: Forms = serde_json::from_str(include_str!("../../data/morphology-verbs.json"))
            .expect("the table is built by tools/morphology/verb_numbers.py");
        t.codes
    });
    let verb = table.get(code.strip_prefix("TH")?)?;
    let row = |label: &str, value: &str| MorphRow {
        label: label.to_owned(),
        value: value.to_owned(),
    };
    let mut rows = vec![row("Function", "Verb")];
    if let Some(language) = &verb.language {
        rows.push(row("Language", language));
    }
    rows.push(row("Stem", &verb.stem));
    rows.push(row("Form", &verb.form));
    Some(MorphPart {
        label: None,
        summary: Some(format!("Verb {} {}", verb.stem, verb.form)),
        rows,
        sentence: Vec::new(),
        unknown: None,
    })
}

#[expect(
    clippy::expect_used,
    reason = "the table is built into the crate, and tests read it"
)]
/// The Open Scriptures descriptions, `HPdxms` to "Pronoun demonstrative masculine singular".
fn oshm_table() -> &'static HashMap<String, String> {
    #[derive(Deserialize)]
    struct Descriptions {
        codes: HashMap<String, String>,
    }
    static TABLE: OnceLock<HashMap<String, String>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let t: Descriptions = serde_json::from_str(include_str!("../../data/morphology-oshm.json"))
            .expect("the tables are built by tools/morphology/build.py");
        t.codes
    })
}

/// A part as Open Scriptures describes it: the part of speech, then the rest of the description.
fn oshm_part(code: &str) -> Option<MorphPart> {
    let described = oshm_table().get(code)?;
    let (function, details) = described.split_once(' ').unwrap_or((described, ""));
    let rows = [("Function", function), ("Details", details)]
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(label, value)| MorphRow {
            label: label.to_owned(),
            value: value.to_owned(),
        })
        .collect();
    Some(MorphPart {
        label: None,
        rows,
        summary: Some(described.clone()),
        sentence: Vec::new(),
        unknown: None,
    })
}

/// One part of a Hebrew code from STEP's table, with its language letter. The exact code wins; the
/// three rules below cover the places where the OSHB module writes a code in another way than STEP's table.
///
/// 1. A common gender `c` is the table's `b`, "either gender": `HSp1cs` is `HSp1bs`.
/// 2. An infinitive without a state, `a` (absolute) or `c` (construct), is written twice in the
///    table: `HVqc` is `HVqcc`.
/// 3. A proper noun without a gender (`HNp`, `ANp`) says only what `HNpm`, `HNpf` and `HNpl` share.
fn hebrew_part(code: &str) -> Option<MorphPart> {
    let table = hebrew_table();
    if let Some(c) = table.get(code) {
        return Some(part_of(c));
    }
    if matches!(code, "HNp" | "ANp") {
        let row = |label: &str, value: &str| MorphRow {
            label: label.to_owned(),
            value: value.to_owned(),
        };
        return Some(MorphPart {
            label: None,
            rows: vec![row("Function", "Noun"), row("Form", "Proper")],
            summary: Some("Proper Noun".to_owned()),
            sentence: Vec::new(),
            unknown: None,
        });
    }
    let chars: Vec<char> = code.chars().collect();
    let either = |at: usize| {
        let mut c = chars.clone();
        *c.get_mut(at)? = 'b';
        table.get(&c.iter().collect::<String>())
    };
    // where the gender letter stands, by the part of speech
    let gender = match chars.get(1) {
        // stem, form, then person or gender
        Some('V') => Some(4),
        // type, person, gender
        Some('P' | 'S') => Some(4),
        // type, gender
        Some('N' | 'A') => Some(3),
        _ => None,
    };
    if let Some(found) = gender
        .filter(|&at| chars.get(at) == Some(&'c'))
        .and_then(either)
    {
        return Some(part_of(found));
    }
    if let [_, 'V', _, last @ ('a' | 'c')] = chars.as_slice() {
        return table.get(&format!("{code}{last}")).map(part_of);
    }
    None
}

/// The parts of a joined code (`HR/Ncfsa`). The first carries the language letter, which is put
/// back on the others. The last part that is not a suffix is the word, the ones before it are
/// prefixes. STEP's table is asked first, then Open Scriptures; a part that neither has keeps its
/// code. `None` when no part is known. The flag says that Open Scriptures was used.
fn hebrew_parts(code: &str) -> Option<(Vec<MorphPart>, bool)> {
    let language = code.chars().next().filter(|c| matches!(c, 'H' | 'A'))?;
    let codes: Vec<String> = code
        .split('/')
        .enumerate()
        .map(|(i, part)| {
            if i == 0 {
                part.to_owned()
            } else {
                format!("{language}{part}")
            }
        })
        .collect();
    let word = codes
        .iter()
        .rposition(|c| c.chars().nth(1) != Some('S'))
        .unwrap_or(0);
    let mut known = false;
    let mut used_oshm = false;
    let parts = codes
        .iter()
        .enumerate()
        .map(|(i, code)| {
            let found = hebrew_part(code).or_else(|| {
                let part = oshm_part(code);
                used_oshm |= part.is_some();
                part
            });
            let mut part = match found {
                Some(part) => {
                    known = true;
                    part
                }
                None => MorphPart {
                    label: None,
                    rows: Vec::new(),
                    summary: None,
                    sentence: Vec::new(),
                    unknown: Some(code.clone()),
                },
            };
            if codes.len() > 1 {
                let label = match i.cmp(&word) {
                    std::cmp::Ordering::Less => "Prefix",
                    std::cmp::Ordering::Equal => "Word",
                    std::cmp::Ordering::Greater => "Suffix",
                };
                part.label = Some(label.to_owned());
            }
            part
        })
        .collect();
    known.then_some((parts, used_oshm))
}

/// An entry of the CrossWire Robinson module as a part: `<hi>Part of Speech</hi>: Verb` lines
/// become rows, and a line with no label is the sentence.
pub(crate) fn part_from_robinson_entry(doc: &Document) -> Option<MorphPart> {
    fn def_children(nodes: &[Node]) -> Option<&[Node]> {
        nodes.iter().find_map(|n| match n {
            Node::Def(d) => Some(d.children.as_slice()),
            Node::Entry(e) => def_children(&e.children),
            _ => None,
        })
    }
    let children = def_children(&doc.nodes)?;
    let mut lines: Vec<&[Node]> = vec![&[]];
    let mut start = 0;
    for (i, n) in children.iter().enumerate() {
        if matches!(n, Node::Unknown(u) if u.tag == "lb") {
            lines.push(children.get(start..i).unwrap_or_default());
            start = i + 1;
        }
    }
    lines.push(children.get(start..).unwrap_or_default());
    let mut rows = Vec::new();
    let mut loose = Vec::new();
    for line in lines.into_iter() {
        // the line break and indentation after `<def>` come before the label
        let skip = line
            .iter()
            .take_while(|n| matches!(n, Node::Text { text } if text.trim().is_empty()))
            .count();
        let line = line.get(skip..).unwrap_or_default();
        if line.is_empty() {
            continue;
        }
        match line.split_first() {
            Some((Node::Emphasis(e), rest)) => {
                let value = osis::plain_text(rest);
                rows.push(MorphRow {
                    label: super::lexicon::collapse(&osis::plain_text(&e.children)),
                    value: super::lexicon::collapse(value.trim_start_matches([':', ' '])),
                });
            }
            _ => loose.push(super::lexicon::collapse(&osis::plain_text(line))),
        }
    }
    let sentence = loose
        .iter()
        .filter(|l| !l.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    if rows.is_empty() && sentence.is_empty() {
        return None;
    }
    Some(MorphPart {
        label: None,
        rows,
        summary: None,
        unknown: None,
        sentence: if sentence.is_empty() {
            Vec::new()
        } else {
            vec![MorphRun {
                text: sentence,
                strong: false,
            }]
        },
    })
}

impl Library {
    /// Expand morphology codes, in order. A code that cannot be expanded is a value, not an error.
    pub fn expand_morphology(&self, codes: &[String]) -> Vec<Morphology> {
        codes.iter().map(|c| self.expand_one(c)).collect()
    }

    fn expand_one(&self, code: &str) -> Morphology {
        let unknown = |reason: String| Morphology::Unknown {
            code: code.to_owned(),
            reason,
        };
        let bare = match scheme_of(code.trim()) {
            Scheme::Greek(bare) => bare,
            Scheme::Hebrew(bare) => {
                return match hebrew_parts(bare) {
                    Some((parts, used_oshm)) => Morphology::Expanded {
                        code: code.to_owned(),
                        scheme: "oshm".to_owned(),
                        source: if used_oshm { OSHM_SOURCE } else { TABLE_SOURCE }.to_owned(),
                        parts,
                    },
                    None => {
                        unknown("The code is not in the app's Hebrew morphology table.".to_owned())
                    }
                };
            }
            Scheme::VerbNumber(bare) => {
                return match verb_number_part(bare) {
                    Some(part) => Morphology::Expanded {
                        code: code.to_owned(),
                        scheme: "strongMorph".to_owned(),
                        source: VERB_SOURCE.to_owned(),
                        parts: vec![part],
                    },
                    None => unknown("The app does not know this verb form number.".to_owned()),
                };
            }
            Scheme::Unknown(reason) => return unknown(reason),
        };
        if let Some(part) = greek_from_table(bare) {
            return Morphology::Expanded {
                code: code.to_owned(),
                scheme: "robinson".to_owned(),
                source: TABLE_SOURCE.to_owned(),
                parts: vec![part],
            };
        }
        match self.robinson_part(bare) {
            Some((module, part)) => Morphology::Expanded {
                code: code.to_owned(),
                scheme: "robinson".to_owned(),
                source: module,
                parts: vec![part],
            },
            None => unknown(
                "The code is not in the app's Greek morphology table, and no Robinson module that lists it is installed."
                    .to_owned(),
            ),
        }
    }

    /// The code in an installed Robinson module (a lexicon that declares `GreekParse`).
    fn robinson_part(&self, code: &str) -> Option<(String, MorphPart)> {
        let infos = self.discover().ok()?;
        let mut ids: Vec<String> = infos
            .iter()
            .filter(|i| kind_of(i) == ModuleKind::Lexicon)
            .filter(|i| i.conf.get_all("Feature").iter().any(|f| f == "GreekParse"))
            .map(|i| i.id().to_owned())
            .collect();
        ids.sort();
        for id in ids {
            let h = self.opened_module(&id).ok()?;
            if let Ok(doc) = h.module.read_entry_doc(code) {
                if let Some(part) = part_from_robinson_entry(&doc) {
                    return Some((id, part));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(runs: &[MorphRun]) -> String {
        runs.iter().map(|r| r.text.as_str()).collect()
    }

    #[test]
    fn capitalised_words_are_strong_and_lower_cased() {
        let r = sentence_runs("an ACTION that was happening - done by a person");
        assert_eq!(text(&r), "an action that was happening - done by a person");
        assert_eq!(
            r.iter()
                .filter(|x| x.strong)
                .map(|x| x.text.as_str())
                .collect::<Vec<_>>(),
            vec!["action"]
        );
        // "I" and "A" alone are not shouting, punctuation stays outside the strong run
        let r = sentence_runs("A thing, DESCRIBING: I");
        assert_eq!(text(&r), "A thing, describing: I");
        assert_eq!(r.iter().filter(|x| x.strong).count(), 1);
        assert_eq!(r[r.len() - 1].text, ": I");
        assert!(sentence_runs("").is_empty());
    }

    #[test]
    fn verb_numbers_give_stem_and_form() {
        let summary = |c: &str| verb_number_part(c).and_then(|p| p.summary);
        assert_eq!(summary("TH8804").as_deref(), Some("Verb Qal Perfect"));
        assert_eq!(summary("TH8799").as_deref(), Some("Verb Qal Imperfect"));
        assert_eq!(
            summary("TH8803").as_deref(),
            Some("Verb Qal Participle passive")
        );
        assert_eq!(summary("TH8686").as_deref(), Some("Verb Hiphil Imperfect"));
        assert_eq!(verb_number_part("TH8754").unwrap().rows[1].value, "Aramaic");
        assert!(verb_number_part("TH9999").is_none());
        assert!(verb_number_part("8804").is_none());
    }

    #[test]
    fn greek_codes_expand_from_the_table() {
        let p = greek_from_table("V-IAI-3S").unwrap();
        let rows: Vec<(&str, &str)> = p
            .rows
            .iter()
            .map(|r| (r.label.as_str(), r.value.as_str()))
            .collect();
        assert_eq!(
            rows,
            vec![
                ("Function", "Verb"),
                ("Tense", "Imperfect"),
                ("Voice", "Active"),
                ("Mood", "Indicative"),
                ("Person", "3rd"),
                ("Number", "Singular")
            ]
        );
        assert_eq!(
            p.summary.as_deref(),
            Some("Verb Imperfect Active Indicative 3rd Singular")
        );
        assert!(p.sentence.iter().any(|r| r.strong && r.text == "action"));
        assert!(greek_from_table("NOPE").is_none());
        assert!(greek_table().len() > 1600);
    }

    #[test]
    fn schemes_are_read_from_the_prefix() {
        assert!(matches!(
            scheme_of("robinson:V-IAI-3S"),
            Scheme::Greek("V-IAI-3S")
        ));
        assert!(matches!(scheme_of("sb:N-NSM"), Scheme::Greek("N-NSM")));
        assert!(matches!(
            scheme_of("ROBINSON:N-NSM"),
            Scheme::Greek("N-NSM")
        ));
        assert!(matches!(scheme_of("V-IAI-3S"), Scheme::Greek("V-IAI-3S")));
        assert!(matches!(scheme_of("CONJ"), Scheme::Greek("CONJ")));
        assert!(matches!(
            scheme_of("strongsMorph:G5719"),
            Scheme::Unknown(_)
        ));
        assert!(matches!(scheme_of("zzz:abc"), Scheme::Unknown(_)));
        assert!(matches!(scheme_of("xyz"), Scheme::Unknown(_)));
        assert!(matches!(scheme_of("robinson:"), Scheme::Unknown(_)));
    }

    #[test]
    fn hebrew_codes_are_told_apart() {
        for code in ["oshm:HVqp3ms", "HNcfsa", "AR/Sp3ms"] {
            assert!(matches!(scheme_of(code), Scheme::Hebrew(_)), "{code}");
        }
        assert!(matches!(scheme_of("HEB"), Scheme::Unknown(_)));
    }

    fn value<'a>(p: &'a MorphPart, label: &str) -> Option<&'a str> {
        p.rows
            .iter()
            .find(|r| r.label == label)
            .map(|r| r.value.as_str())
    }

    #[test]
    fn hebrew_parts_get_the_language_letter_and_a_label() {
        let (p, used_oshm) = hebrew_parts("HC/Td/Ncfsa/Sp3ms").unwrap();
        assert!(!used_oshm);
        let labels: Vec<_> = p.iter().map(|p| p.label.as_deref()).collect();
        assert_eq!(
            labels,
            vec![Some("Prefix"), Some("Prefix"), Some("Word"), Some("Suffix")]
        );
        assert_eq!(value(&p[2], "Function"), Some("Noun"));
        assert_eq!(value(&p[2], "State"), Some("Absolute"));
        // an Aramaic code looks its later parts up as Aramaic
        let (p, _) = hebrew_parts("AR/Sp3mp").unwrap();
        assert_eq!(value(&p[0], "Function"), Some("Preposition"));
        assert!(p[1].unknown.is_none());
        // one word alone has no label, and the fields written inside a field are rows of their own
        let (p, _) = hebrew_parts("HVqp3ms").unwrap();
        assert_eq!(p.len(), 1);
        assert!(p[0].label.is_none());
        assert_eq!(value(&p[0], "Stem"), Some("Qal"));
        assert_eq!(value(&p[0], "Voice"), Some("Active"));
        assert_eq!(value(&p[0], "Mood"), Some("Indicative"));
        assert!(hebrew_table().len() > 900);
    }

    #[test]
    fn hebrew_codes_written_another_way_follow_the_listed_rules() {
        for (oshb, step) in [
            ("HSp1cs", "HSp1bs"),
            ("HPp1cp", "HPp1bp"),
            ("HVqc", "HVqcc"),
            ("HVqa", "HVqaa"),
        ] {
            assert!(!hebrew_table().contains_key(oshb), "{oshb} needs no rule");
            assert_eq!(hebrew_part(oshb), hebrew_part(step), "{oshb}");
            assert!(hebrew_part(oshb).is_some(), "{oshb}");
        }
        // a code with `c` that the table has is taken as it is
        assert_eq!(
            hebrew_part("HVqp3cp").map(|p| p.rows.len()),
            hebrew_table().get("HVqp3cp").map(|c| c.fields.len())
        );
        let p = hebrew_part("HNp").unwrap();
        assert_eq!(value(&p, "Form"), Some("Proper"));
        assert_eq!(value(&p, "Gender"), None);
        assert!(p.sentence.is_empty());
    }

    #[test]
    fn hebrew_parts_step_lacks_come_from_open_scriptures() {
        let (p, used_oshm) = hebrew_parts("HTa/Ncfsa").unwrap();
        assert!(used_oshm);
        assert_eq!(value(&p[0], "Function"), Some("Particle"));
        assert_eq!(value(&p[0], "Details"), Some("affirmation"));
        assert!(p[0].sentence.is_empty());
        assert_eq!(
            value(&hebrew_parts("HPdxms").unwrap().0[0], "Details"),
            Some("demonstrative masculine singular")
        );
        assert!(oshm_table().len() > 900);
    }

    #[test]
    fn hebrew_parts_no_table_has_keep_their_code() {
        let (p, _) = hebrew_parts("HTz/Ncfsa").unwrap();
        assert_eq!(p[0].unknown.as_deref(), Some("HTz"));
        assert!(p[0].rows.is_empty());
        assert_eq!(p[0].label.as_deref(), Some("Prefix"));
        assert!(p[1].unknown.is_none());
        assert!(hebrew_parts("HTz").is_none());
        assert!(hebrew_parts("Xyz").is_none());
        assert!(hebrew_parts("").is_none());
        assert!(hebrew_part("HPdxms").is_none());
    }

    #[test]
    fn robinson_module_entry_gives_rows() {
        let raw = "<title><hi rend=\"bold\">P-GS</hi></title>\n<def>\n<hi rend=\"italic\">Part of Speech</hi>: Personal pronoun<lb/><hi rend=\"italic\">Case</hi>: Genitive<lb/><hi rend=\"italic\">Number</hi>: Singular\n</def>\n</entryFree>";
        let p = part_from_robinson_entry(&osis::parse(raw)).unwrap();
        assert_eq!(
            p.rows,
            vec![
                MorphRow {
                    label: "Part of Speech".into(),
                    value: "Personal pronoun".into()
                },
                MorphRow {
                    label: "Case".into(),
                    value: "Genitive".into()
                },
                MorphRow {
                    label: "Number".into(),
                    value: "Singular".into()
                },
            ]
        );
        assert!(p.sentence.is_empty());
        // an entry that is only a sentence
        let raw = "<def>\nHEBrew transliterated word (indeclinable)\n</def>";
        let p = part_from_robinson_entry(&osis::parse(raw)).unwrap();
        assert!(p.rows.is_empty());
        assert_eq!(
            text(&p.sentence),
            "HEBrew transliterated word (indeclinable)"
        );
        assert!(part_from_robinson_entry(&osis::parse("<def></def>")).is_none());
        assert!(part_from_robinson_entry(&osis::parse("no def here")).is_none());
    }
}
