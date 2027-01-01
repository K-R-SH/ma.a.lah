//! The grammar the line below a word shows, and how the reader has chosen to mark it.
//!
//! [`of`] reads a word's morphology codes: a verb's tense, voice and mood in Greek, its stem and
//! form in Hebrew and Aramaic, a noun's gender and number. It says what the word is, never what it
//! looks like: the app turns the parts into shapes and colours with the chosen [`GrammarStyle`].
//! The groups are the ones STEP's `color_code_grammar.js` marks. A code or a stem outside them
//! gives nothing, and nothing is guessed from a Strong's number.

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::morphology::{scheme_of, Scheme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum GreekTense {
    Present,
    Imperfect,
    Aorist,
    Perfect,
    Pluperfect,
    Future,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum GreekMood {
    Indicative,
    Imperative,
    Subjunctive,
    Optative,
    Infinitive,
    Participle,
}

/// The forms of a Hebrew or Aramaic verb, in the groups STEP draws alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum HebrewForm {
    /// Perfect and sequential imperfect.
    Past,
    /// Imperfect and sequential perfect.
    Future,
    /// Jussive and cohortative.
    Wish,
    Imperative,
    Infinitive,
    Participle,
}

/// What a stem does to the verb's action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum StemGroup {
    Simple,
    Intensive,
    Causative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Voice {
    Active,
    Middle,
    Passive,
    /// The code does not say which of the two.
    MiddleOrPassive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Masculine,
    Feminine,
    Neuter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum GrammaticalNumber {
    Singular,
    Plural,
}

/// What a tagged word is, as far as its line and colour show it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Grammar {
    GreekVerb {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        tense: Option<GreekTense>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        voice: Option<Voice>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        mood: Option<GreekMood>,
    },
    /// Hebrew or Aramaic.
    HebrewVerb {
        stem: StemGroup,
        form: HebrewForm,
        voice: Voice,
    },
    Noun {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        gender: Option<Gender>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        number: Option<GrammaticalNumber>,
    },
}

/// The grammar of a word with these codes: the first code that is a verb, else the first noun.
#[must_use]
pub fn of(codes: &[String]) -> Option<Grammar> {
    let mut noun = None;
    for code in codes {
        match one(code.trim()) {
            Some(found @ Grammar::Noun { .. }) => noun = noun.or(Some(found)),
            Some(verb) => return Some(verb),
            None => {}
        }
    }
    noun
}

fn one(code: &str) -> Option<Grammar> {
    match scheme_of(code) {
        Scheme::Greek(bare) => greek(bare),
        Scheme::Hebrew(bare) => hebrew(bare),
        Scheme::VerbNumber(bare) => verb_number(bare),
        Scheme::Unknown(_) => None,
    }
}

/// `V-2AAM-2P`, `V-PAP-NPM`, `N-ASM-P`.
fn greek(code: &str) -> Option<Grammar> {
    let mut parts = code.split('-');
    match (parts.next()?, parts.next()?) {
        ("V", verb) => {
            // A leading digit says "second aorist" and the like, which is drawn as the tense.
            let mut letters = verb
                .trim_start_matches(|c: char| c.is_ascii_digit())
                .chars();
            let tense = match letters.next()? {
                'P' => Some(GreekTense::Present),
                'I' => Some(GreekTense::Imperfect),
                'A' => Some(GreekTense::Aorist),
                'R' => Some(GreekTense::Perfect),
                'L' => Some(GreekTense::Pluperfect),
                'F' => Some(GreekTense::Future),
                _ => None,
            };
            // Deponents count as the voice they are written in.
            let voice = match letters.next()? {
                'A' | 'Q' => Some(Voice::Active),
                'M' | 'D' => Some(Voice::Middle),
                'P' | 'O' => Some(Voice::Passive),
                'E' | 'N' => Some(Voice::MiddleOrPassive),
                _ => None,
            };
            let mood = match letters.next()? {
                'I' => Some(GreekMood::Indicative),
                'M' => Some(GreekMood::Imperative),
                'S' => Some(GreekMood::Subjunctive),
                'O' => Some(GreekMood::Optative),
                'N' => Some(GreekMood::Infinitive),
                'P' => Some(GreekMood::Participle),
                _ => None,
            };
            (tense.is_some() || mood.is_some()).then_some(Grammar::GreekVerb { tense, voice, mood })
        }
        // Case, number, gender.
        ("N", noun) => {
            let mut letters = noun.chars().skip(1);
            let number = match letters.next() {
                Some('S') => Some(GrammaticalNumber::Singular),
                Some('P') => Some(GrammaticalNumber::Plural),
                _ => None,
            };
            let gender = match letters.next() {
                Some('M') => Some(Gender::Masculine),
                Some('F') => Some(Gender::Feminine),
                Some('N') => Some(Gender::Neuter),
                _ => None,
            };
            // `N-PRI` and the like are not a case, number and gender.
            (noun.len() == 3 && (gender.is_some() || number.is_some()))
                .then_some(Grammar::Noun { gender, number })
        }
        _ => None,
    }
}

/// A Hebrew or Aramaic code, joined parts and all: `HC/Vhw3ms`.
fn hebrew(code: &str) -> Option<Grammar> {
    let mut chars = code.chars();
    let language = chars.next().filter(|c| matches!(c, 'H' | 'A'))?;
    // The word is the last part that is not a suffix, as in the word panel.
    let word = chars
        .as_str()
        .split('/')
        .rfind(|part| !part.starts_with('S'))?;
    let mut letters = word.chars();
    match letters.next()? {
        'V' => {
            let (stem, voice) = stem(language, letters.next()?)?;
            let form = match letters.next()? {
                'p' | 'w' => HebrewForm::Past,
                'i' | 'q' | 'u' | 'n' => HebrewForm::Future,
                'j' | 'h' => HebrewForm::Wish,
                // STEP writes the cohortative `c`, with a person, and the OSHB writes the
                // infinitive construct `c`, without one.
                'c' if letters.next().is_some_and(|p| p.is_ascii_digit()) => HebrewForm::Wish,
                'c' | 'a' | 'f' => HebrewForm::Infinitive,
                'v' => HebrewForm::Imperative,
                'r' | 's' => HebrewForm::Participle,
                _ => return None,
            };
            Some(Grammar::HebrewVerb { stem, form, voice })
        }
        // Type, gender, number, state.
        'N' => {
            letters.next()?;
            let gender = match letters.next() {
                Some('m') => Some(Gender::Masculine),
                Some('f') => Some(Gender::Feminine),
                _ => None,
            };
            let number = match letters.next() {
                Some('s') => Some(GrammaticalNumber::Singular),
                Some('p' | 'd') => Some(GrammaticalNumber::Plural),
                _ => None,
            };
            (gender.is_some() || number.is_some()).then_some(Grammar::Noun { gender, number })
        }
        _ => None,
    }
}

/// STEP's groups and voices of the stem letters (`C_defaultHebrewCodeOfStem` and the Aramaic one).
fn stem(language: char, letter: char) -> Option<(StemGroup, Voice)> {
    use StemGroup::{Causative, Intensive, Simple};
    use Voice::{Active, Middle, Passive};
    Some(match (language, letter) {
        ('H' | 'A', 'q') => (Simple, Active),
        ('H', 'N') | ('A', 'Q') => (Simple, Passive),
        ('H', 't') | ('A', 'i' | 't') => (Simple, Middle),
        ('H' | 'A', 'p') => (Intensive, Active),
        ('H', 'P' | 'u' | 'D' | 'O') | ('A', 'u') => (Intensive, Passive),
        ('A', 'P' | 'M') => (Intensive, Middle),
        ('H', 'h' | 'c') | ('A', 'a' | 'h' | 'e') => (Causative, Active),
        ('H' | 'A', 'H') => (Causative, Passive),
        ('H' | 'A', 'v') => (Causative, Middle),
        _ => return None,
    })
}

/// A KJV Old Testament verb number (`TH8804`), by its stem and form names.
fn verb_number(code: &str) -> Option<Grammar> {
    #[derive(Deserialize)]
    struct Verb {
        stem: String,
        form: String,
        language: Option<String>,
    }
    #[derive(Deserialize)]
    struct Forms {
        codes: HashMap<String, Verb>,
    }
    static TABLE: OnceLock<HashMap<String, Verb>> = OnceLock::new();
    #[expect(
        clippy::expect_used,
        reason = "the table is built into the crate, and tests read it"
    )]
    let table = TABLE.get_or_init(|| {
        let t: Forms = serde_json::from_str(include_str!("../../data/morphology-verbs.json"))
            .expect("the table is built by tools/morphology/verb_numbers.py");
        t.codes
    });
    let verb = table.get(code.strip_prefix("TH")?)?;
    let language = if verb.language.as_deref() == Some("Aramaic") {
        'A'
    } else {
        'H'
    };
    let letter = match (language, verb.stem.as_str()) {
        ('H', "Qal") | ('A', "Peal") => 'q',
        ('H', "Niphal") => 'N',
        ('H', "Hithpael") => 't',
        ('H', "Piel") | ('A', "Pael") => 'p',
        ('H', "Pual") => 'P',
        ('H', "Hothpaal") | ('A', "Hithpeel") => 'u',
        ('A', "Hithpaal") => 'M',
        ('H', "Hiphil") | ('A', "Haphel") => 'h',
        ('A', "Shaphel") => 'e',
        ('H' | 'A', "Hophal") => 'H',
        _ => return None,
    };
    let (stem, voice) = stem(language, letter)?;
    let form = match verb.form.as_str() {
        "Perfect" => HebrewForm::Past,
        "Imperfect" => HebrewForm::Future,
        "Imperative" => HebrewForm::Imperative,
        "Infinitive" => HebrewForm::Infinitive,
        "Participle" | "Participle active" | "Participle passive" => HebrewForm::Participle,
        _ => return None,
    };
    Some(Grammar::HebrewVerb { stem, form, voice })
}

/// The shapes a line below a word can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LineShape {
    Solid,
    Dashes,
    Dots,
    Double,
    DashDot,
    DashDotDot,
    Arrow,
    BackArrow,
    ShortArrow,
    ShortBackArrow,
}

/// What the reader changed for one tense, mood, form or stem. What is not set stays as STEP's
/// default, which the app holds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct GrammarMark {
    /// Used where this part is shown by the shape of the line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub shape: Option<LineShape>,
    /// Used where it is shown by colour: a swatch name (`red`) or `#rrggbb`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub colour: Option<String>,
    /// Do not mark this part.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub off: bool,
}

/// The chosen marks. The default is STEP's "verb aspect" set.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GrammarStyle {
    #[serde(default)]
    pub tenses: BTreeMap<GreekTense, GrammarMark>,
    #[serde(default)]
    pub moods: BTreeMap<GreekMood, GrammarMark>,
    #[serde(default)]
    pub forms: BTreeMap<HebrewForm, GrammarMark>,
    #[serde(default)]
    pub stems: BTreeMap<StemGroup, GrammarMark>,
    /// Greek only: the line shows the mood and the colour the tense.
    #[serde(default)]
    pub swap: bool,
    /// A tint behind passive verbs.
    #[serde(default)]
    pub passive_tint: Tint,
    /// A tint behind middle verbs.
    #[serde(default)]
    pub middle_tint: Tint,
    /// Colour nouns by gender, and set their weight by number.
    #[serde(default)]
    pub nouns: bool,
    /// The colour of each gender; only the colour of the mark is used.
    #[serde(default)]
    pub genders: BTreeMap<Gender, GrammarMark>,
    /// How plural nouns are set, bold when not chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub plural: Option<Weight>,
    /// How singular nouns are set, normal when not chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub singular: Option<Weight>,
}

/// The weight of a noun's letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Weight {
    Normal,
    Bold,
}

/// A colour behind verbs of one voice. Off unless the reader switches it on.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Tint {
    #[serde(default)]
    pub on: bool,
    /// A swatch name or `#rrggbb`; STEP's tint for the voice when not chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub colour: Option<String>,
}

fn tint(v: Option<&Value>) -> Tint {
    Tint {
        on: v
            .and_then(|t| t.get("on"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        colour: v
            .and_then(|t| t.get("colour"))
            .and_then(Value::as_str)
            .filter(|c| colour_is_valid(c))
            .map(str::to_owned),
    }
}

/// The saved marks of one group, without the entries that are wrong.
fn marks<K: Ord + DeserializeOwned>(v: Option<&Value>) -> BTreeMap<K, GrammarMark> {
    let Some(entries) = v.and_then(Value::as_object) else {
        return BTreeMap::new();
    };
    entries
        .iter()
        .filter_map(|(key, mark)| {
            let key = serde_json::from_value(Value::String(key.clone())).ok()?;
            let mark = mark.as_object()?;
            let mark = GrammarMark {
                shape: mark
                    .get("shape")
                    .and_then(|s| serde_json::from_value(s.clone()).ok()),
                colour: mark
                    .get("colour")
                    .and_then(Value::as_str)
                    .filter(|c| colour_is_valid(c))
                    .map(str::to_owned),
                off: mark.get("off").and_then(Value::as_bool).unwrap_or(false),
            };
            (mark != GrammarMark::default()).then_some((key, mark))
        })
        .collect()
}

fn colour_is_valid(c: &str) -> bool {
    match c.strip_prefix('#') {
        Some(hex) => hex.len() == 6 && hex.chars().all(|h| h.is_ascii_hexdigit()),
        None => !c.is_empty() && c.len() <= 16 && c.chars().all(|l| l.is_ascii_lowercase()),
    }
}

fn weight(v: Option<&Value>) -> Option<Weight> {
    v.and_then(|w| Weight::deserialize(w).ok())
}

impl GrammarStyle {
    /// A style as saved in the settings file. An entry that is wrong is left out, so it has the
    /// default; `None` when the value is not a style at all.
    pub(crate) fn from_saved(value: &Value) -> Option<GrammarStyle> {
        let o = value.as_object()?;
        let flag = |k: &str| o.get(k).and_then(Value::as_bool).unwrap_or(false);
        Some(GrammarStyle {
            tenses: marks(o.get("tenses")),
            moods: marks(o.get("moods")),
            forms: marks(o.get("forms")),
            stems: marks(o.get("stems")),
            swap: flag("swap"),
            passive_tint: tint(o.get("passiveTint")),
            middle_tint: tint(o.get("middleTint")),
            nouns: flag("nouns"),
            genders: marks(o.get("genders")),
            plural: weight(o.get("plural")),
            singular: weight(o.get("singular")),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_style_keeps_what_is_right_of_tints_and_nouns() {
        let saved = serde_json::json!({
            "passiveTint": { "on": true, "colour": "#112233" },
            "middleTint": { "on": "yes", "colour": "not a colour!" },
            "genders": { "neuter": { "colour": "teal" }, "other": { "colour": "red" } },
            "plural": "normal",
            "singular": "huge",
        });
        let style = GrammarStyle::from_saved(&saved).unwrap_or_default();
        assert_eq!(
            style.passive_tint,
            Tint {
                on: true,
                colour: Some("#112233".to_owned())
            }
        );
        assert_eq!(style.middle_tint, Tint::default());
        assert_eq!(style.genders.keys().collect::<Vec<_>>(), [&Gender::Neuter]);
        assert_eq!(style.plural, Some(Weight::Normal));
        assert_eq!(style.singular, None);
    }

    fn read(codes: &[&str]) -> Option<Grammar> {
        of(&codes.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>())
    }

    fn greek_parts(code: &str) -> (Option<GreekTense>, Option<Voice>, Option<GreekMood>) {
        match read(&[code]) {
            Some(Grammar::GreekVerb { tense, voice, mood }) => (tense, voice, mood),
            other => panic!("{code}: {other:?}"),
        }
    }

    fn hebrew_parts(code: &str) -> (StemGroup, HebrewForm) {
        match read(&[code]) {
            Some(Grammar::HebrewVerb { stem, form, .. }) => (stem, form),
            other => panic!("{code}: {other:?}"),
        }
    }

    #[test]
    fn every_greek_tense_and_mood() {
        use GreekMood as M;
        use GreekTense as T;
        for (letter, tense) in [
            ('P', T::Present),
            ('I', T::Imperfect),
            ('A', T::Aorist),
            ('R', T::Perfect),
            ('L', T::Pluperfect),
            ('F', T::Future),
        ] {
            assert_eq!(
                greek_parts(&format!("robinson:V-{letter}AI-3S")).0,
                Some(tense)
            );
        }
        for (letter, mood) in [
            ('I', M::Indicative),
            ('M', M::Imperative),
            ('S', M::Subjunctive),
            ('O', M::Optative),
            ('N', M::Infinitive),
            ('P', M::Participle),
        ] {
            assert_eq!(greek_parts(&format!("V-PA{letter}")).2, Some(mood));
        }
    }

    #[test]
    fn greek_voices_and_second_tenses() {
        for (letter, voice) in [
            ('A', Voice::Active),
            ('M', Voice::Middle),
            ('D', Voice::Middle),
            ('P', Voice::Passive),
            ('O', Voice::Passive),
            ('E', Voice::MiddleOrPassive),
            ('N', Voice::MiddleOrPassive),
        ] {
            assert_eq!(greek_parts(&format!("sb:V-P{letter}I-3S")).1, Some(voice));
        }
        assert_eq!(
            greek_parts("robinson:V-2AAI-3S-ATT").0,
            Some(GreekTense::Aorist)
        );
    }

    #[test]
    fn every_hebrew_form() {
        use HebrewForm as F;
        for (code, form) in [
            ("oshm:HVqp3ms", F::Past),
            ("oshm:HVqw3ms", F::Past),
            ("oshm:HVqi3ms", F::Future),
            ("oshm:HVqq3ms", F::Future),
            ("oshm:HVqu3ms", F::Future),
            ("oshm:HVqj3ms", F::Wish),
            ("oshm:HVqh1cs", F::Wish),
            ("oshm:HVqc1cs", F::Wish),
            ("oshm:HVqv2ms", F::Imperative),
            ("oshm:HVqc", F::Infinitive),
            ("oshm:HVqa", F::Infinitive),
            ("oshm:HVqcc", F::Infinitive),
            ("oshm:HVqrmsa", F::Participle),
            ("oshm:HVqsmsa", F::Participle),
        ] {
            assert_eq!(hebrew_parts(code).1, form, "{code}");
        }
    }

    #[test]
    fn hebrew_and_aramaic_stem_groups() {
        use StemGroup as S;
        for (codes, group) in [
            (["HVq", "HVN", "HVt", "AVq", "AVQ", "AVi"], S::Simple),
            (["HVp", "HVP", "HVu", "AVp", "AVP", "AVM"], S::Intensive),
            (["HVh", "HVH", "HVc", "AVa", "AVe", "AVv"], S::Causative),
        ] {
            for code in codes {
                assert_eq!(hebrew_parts(&format!("oshm:{code}p3ms")).0, group, "{code}");
            }
        }
        // A stem STEP does not mark.
        assert_eq!(read(&["oshm:HVop3ms"]), None);
    }

    #[test]
    fn a_joined_code_uses_the_word() {
        assert_eq!(
            hebrew_parts("oshm:HC/Vhw3ms"),
            (StemGroup::Causative, HebrewForm::Past)
        );
        assert_eq!(
            hebrew_parts("oshm:HVqp3ms/Sp3ms"),
            (StemGroup::Simple, HebrewForm::Past)
        );
    }

    #[test]
    fn kjv_verb_numbers() {
        assert_eq!(
            hebrew_parts("strongMorph:TH8686"),
            (StemGroup::Causative, HebrewForm::Future)
        );
        assert_eq!(read(&["strongMorph:TH1"]), None);
    }

    #[test]
    fn nouns_have_gender_and_number() {
        let noun = |gender, number| Some(Grammar::Noun { gender, number });
        assert_eq!(
            read(&["robinson:N-GSM-P"]),
            noun(Some(Gender::Masculine), Some(GrammaticalNumber::Singular))
        );
        assert_eq!(
            read(&["oshm:HR/Ncfda"]),
            noun(Some(Gender::Feminine), Some(GrammaticalNumber::Plural))
        );
        assert_eq!(read(&["oshm:HNpm"]), noun(Some(Gender::Masculine), None));
        assert_eq!(read(&["robinson:N-PRI"]), None);
    }

    #[test]
    fn the_first_verb_wins_over_a_noun() {
        let grammar = read(&["robinson:T-ASM", "robinson:N-ASM", "robinson:V-AAM-2P"]);
        assert!(matches!(grammar, Some(Grammar::GreekVerb { .. })));
        assert!(matches!(
            read(&["robinson:CONJ", "robinson:N-ASM"]),
            Some(Grammar::Noun { .. })
        ));
    }

    #[test]
    fn other_schemes_give_nothing() {
        for code in [
            "packard:VAI-AAI3S",
            "TOS:HVqp3ms",
            "strongsMorph:G5723",
            "robinson:CONJ",
            "",
        ] {
            assert_eq!(read(&[code]), None, "{code}");
        }
    }
}
