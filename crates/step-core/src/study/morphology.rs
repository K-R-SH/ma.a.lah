//! Morphology: the codes a tagged word carries, expanded into labelled rows and a sentence.
//!
//! The Greek table is STEP's own (TEGMC, from STEPBible-Data, CC BY 4.0), turned into
//! `data/morphology-greek.json` by `tools/morphology/build.py`. A code the table lacks is looked up
//! in an installed CrossWire Robinson module (`Feature = GreekParse`) if there is one, and is
//! otherwise given back as it is with a reason. Nothing is guessed.

use std::collections::HashMap;
use std::sync::OnceLock;

use jsword_rs::osis::{self, Document, Node};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::library::{kind_of, Library, ModuleKind};

/// The source line for the built-in tables, which the panel shows.
pub const TABLE_SOURCE: &str = "table";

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
    /// `Prefix` or `Word` for the parts of a joined Hebrew code, none otherwise.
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Morphology {
    #[serde(rename_all = "camelCase")]
    Expanded {
        /// The code as the word carries it.
        code: String,
        /// `robinson`.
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

fn greek_table() -> &'static HashMap<String, TableCode> {
    static TABLE: OnceLock<HashMap<String, TableCode>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let t: Table = serde_json::from_str(include_str!("../../data/morphology-greek.json"))
            .expect("data/morphology-greek.json is built by tools/morphology/build.py");
        t.codes
    })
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
            let at = word.find(core).unwrap_or(0);
            push(word[..at].to_owned(), false);
            push(core.to_lowercase(), true);
            push(word[at + core.len()..].to_owned(), false);
        } else {
            push(word.to_owned(), false);
        }
    }
    runs
}

/// Where a code comes from, by its prefix.
enum Scheme<'a> {
    Greek(&'a str),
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
                "oshm" => {
                    Scheme::Unknown("Hebrew morphology codes are not built in yet.".to_owned())
                }
                _ => Scheme::Unknown(format!(
                    "The code scheme {prefix:?} is not one the app knows."
                )),
            };
        }
    }
    if code.contains('-') || greek_table().contains_key(code) {
        Scheme::Greek(code)
    } else {
        Scheme::Unknown("The code is not in the app's tables.".to_owned())
    }
}

fn greek_from_table(code: &str) -> Option<MorphPart> {
    let c = greek_table().get(code)?;
    Some(MorphPart {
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
    })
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
            lines.push(&children[start..i]);
            start = i + 1;
        }
    }
    lines.push(&children[start..]);
    let mut rows = Vec::new();
    let mut loose = Vec::new();
    for line in lines.into_iter() {
        // the line break and indentation after `<def>` come before the label
        let skip = line
            .iter()
            .take_while(|n| matches!(n, Node::Text { text } if text.trim().is_empty()))
            .count();
        let line = &line[skip..];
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
        assert!(matches!(scheme_of("oshm:HVqp3ms"), Scheme::Unknown(_)));
        assert!(matches!(scheme_of("zzz:abc"), Scheme::Unknown(_)));
        assert!(matches!(scheme_of("xyz"), Scheme::Unknown(_)));
        assert!(matches!(scheme_of("robinson:"), Scheme::Unknown(_)));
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
