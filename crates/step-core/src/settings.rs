//! Reading settings: one JSON file, defaults for anything missing, atomic writes.

use crate::sync::Locked;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use crate::error::{Error, ErrorCode, Result};
use crate::study::{GrammarStyle, STEP_LEXICON};

pub const TEXT_SIZE_MIN: u8 = 14;
pub const TEXT_SIZE_MAX: u8 = 28;
pub const TEXT_SIZE_DEFAULT: u8 = 19;
const FILE_VERSION: u32 = 1;
const FILE_NAME: &str = "settings.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    System,
}

/// What the Settings screen shows and changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a switch of its own on the Settings screen"
)]
pub struct Settings {
    pub theme: Theme,
    /// Pixels, 14 to 28.
    pub text_size: u8,
    pub red_letters: bool,
    pub verse_numbers: bool,
    /// A 2px line below each word that has Strong's data. Off means clean text.
    pub study_marks: bool,
    /// A small popup with a word's meaning on hover, or on a first tap. Needs `study_marks`.
    pub quick_lexicon: bool,
    /// The lexicon the word panel shows Greek numbers from: `step` or a lexicon module's id.
    pub greek_lexicon: String,
    /// The same for Hebrew numbers.
    pub hebrew_lexicon: String,
    /// Lines of the interleaved view name their version and full reference.
    pub version_reference: bool,
    /// While differences are shown, leave out the lines of Study marks.
    pub differences_hide_study: bool,
    /// The Bibles whose search also matches other forms of a word.
    pub word_forms: Vec<String>,
    /// The lines the interlinear view shows under each word.
    pub interlinear_lines: Vec<InterlinearLine>,
    /// Headings that are not part of the Bible's text.
    pub headings: bool,
    /// Start every verse on a new line.
    pub verse_lines: bool,
    /// The line below a verb also shows its grammar. Needs `study_marks`.
    pub grammar_marks: bool,
    /// English text in `OpenDyslexic`.
    pub dyslexia_font: bool,
    /// How the grammar is marked.
    pub grammar_style: GrammarStyle,
    /// Marks the person saved, by the name given to them.
    pub grammar_sets: BTreeMap<String, GrammarStyle>,
}

/// A line under a word in the interlinear view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum InterlinearLine {
    /// The dictionary form, from the lexicon.
    Original,
    Transliteration,
    /// The module's morphology codes.
    Grammar,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            theme: Theme::System,
            text_size: TEXT_SIZE_DEFAULT,
            red_letters: true,
            verse_numbers: true,
            study_marks: false,
            quick_lexicon: true,
            greek_lexicon: STEP_LEXICON.to_owned(),
            hebrew_lexicon: STEP_LEXICON.to_owned(),
            version_reference: false,
            differences_hide_study: true,
            word_forms: Vec::new(),
            interlinear_lines: vec![InterlinearLine::Original, InterlinearLine::Transliteration],
            headings: true,
            verse_lines: false,
            grammar_marks: false,
            dyslexia_font: false,
            grammar_style: GrammarStyle::default(),
            grammar_sets: BTreeMap::new(),
        }
    }
}

impl Settings {
    /// Check the values. A text size outside 14 to 28 is refused.
    pub fn validate(&self) -> Result<()> {
        if !(TEXT_SIZE_MIN..=TEXT_SIZE_MAX).contains(&self.text_size) {
            return Err(Error::new(
                ErrorCode::InvalidTextSize,
                format!(
                    "Text size {} is not allowed. Use a size from {TEXT_SIZE_MIN} to {TEXT_SIZE_MAX}.",
                    self.text_size
                ),
            ));
        }
        Ok(())
    }
}

/// What is in the file: the settings plus app bookkeeping the UI does not see.
#[derive(Debug, Clone, Default)]
struct Stored {
    settings: Settings,
    /// Ids of included modules the user removed, so they are not installed again.
    removed_bundled: Vec<String>,
}

impl Stored {
    fn to_json(&self) -> serde_json::Result<Value> {
        let mut m = Map::new();
        m.insert("version".into(), FILE_VERSION.into());
        // The settings are a struct, so this is always an object.
        if let Value::Object(s) = serde_json::to_value(&self.settings)? {
            m.extend(s);
        }
        m.insert(
            "removedBundled".into(),
            serde_json::to_value(&self.removed_bundled)?,
        );
        Ok(Value::Object(m))
    }

    /// A key that is missing or has a wrong type or value gets its default.
    fn from_object(o: &Map<String, Value>) -> Stored {
        let d = Settings::default();
        let theme = o
            .get("theme")
            .and_then(|v| serde_json::from_value::<Theme>(v.clone()).ok())
            .unwrap_or(d.theme);
        let text_size = o
            .get("textSize")
            .and_then(Value::as_u64)
            .and_then(|n| u8::try_from(n).ok())
            .filter(|n| (TEXT_SIZE_MIN..=TEXT_SIZE_MAX).contains(n))
            .unwrap_or(d.text_size);
        let flag = |k: &str, default: bool| o.get(k).and_then(Value::as_bool).unwrap_or(default);
        let text = |k: &str, default: String| {
            o.get(k)
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map_or(default, str::to_owned)
        };
        let ids = |k: &str| -> Vec<String> {
            o.get(k)
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default()
        };
        Stored {
            settings: Settings {
                theme,
                text_size,
                red_letters: flag("redLetters", d.red_letters),
                verse_numbers: flag("verseNumbers", d.verse_numbers),
                study_marks: flag("studyMarks", d.study_marks),
                quick_lexicon: flag("quickLexicon", d.quick_lexicon),
                greek_lexicon: text("greekLexicon", d.greek_lexicon),
                hebrew_lexicon: text("hebrewLexicon", d.hebrew_lexicon),
                version_reference: flag("versionReference", d.version_reference),
                differences_hide_study: flag("differencesHideStudy", d.differences_hide_study),
                word_forms: ids("wordForms"),
                interlinear_lines: o
                    .get("interlinearLines")
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or(d.interlinear_lines),
                headings: flag("headings", d.headings),
                verse_lines: flag("verseLines", d.verse_lines),
                grammar_marks: flag("grammarMarks", d.grammar_marks),
                dyslexia_font: flag("dyslexiaFont", d.dyslexia_font),
                grammar_style: o
                    .get("grammarStyle")
                    .and_then(GrammarStyle::from_saved)
                    .unwrap_or(d.grammar_style),
                grammar_sets: o
                    .get("grammarSets")
                    .and_then(Value::as_object)
                    .map(|sets| {
                        sets.iter()
                            .filter(|(name, _)| !name.trim().is_empty())
                            .filter_map(|(name, style)| {
                                Some((name.clone(), GrammarStyle::from_saved(style)?))
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
            },
            removed_bundled: ids("removedBundled"),
        }
    }
}

/// The settings file and its in-memory copy.
pub struct SettingsStore {
    path: PathBuf,
    state: Mutex<Stored>,
}

impl SettingsStore {
    /// Read `<config>/settings.json`. A missing file gives the defaults. A file that is not valid
    /// settings is renamed to `settings.json.bad` and the defaults are used.
    pub fn open(config_dir: &Path) -> Result<SettingsStore> {
        std::fs::create_dir_all(config_dir)
            .map_err(|e| Error::io("create the settings folder", e))?;
        let path = config_dir.join(FILE_NAME);
        let stored = match std::fs::read(&path) {
            Ok(bytes) => {
                if let Ok(Value::Object(o)) = serde_json::from_slice::<Value>(&bytes) {
                    Stored::from_object(&o)
                } else {
                    let bad = config_dir.join(format!("{FILE_NAME}.bad"));
                    std::fs::rename(&path, &bad)
                        .map_err(|e| Error::io("keep the unreadable settings file", e))?;
                    Stored::default()
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Stored::default(),
            Err(e) => return Err(Error::io("read the settings file", e)),
        };
        Ok(SettingsStore {
            path,
            state: Mutex::new(stored),
        })
    }

    pub fn get(&self) -> Settings {
        self.state.locked().settings.clone()
    }

    /// Validate, save and then apply. On failure the saved settings stay as they were.
    pub fn set(&self, settings: Settings) -> Result<Settings> {
        settings.validate()?;
        let mut state = self.state.locked();
        let next = Stored {
            settings: settings.clone(),
            removed_bundled: state.removed_bundled.clone(),
        };
        self.write(&next)?;
        *state = next;
        Ok(settings)
    }

    /// A module that is removed takes its choice of other word forms with it.
    pub(crate) fn forget_word_forms(&self, id: &str) -> Result<()> {
        let mut state = self.state.locked();
        if !state.settings.word_forms.iter().any(|x| x == id) {
            return Ok(());
        }
        let mut next = state.clone();
        next.settings.word_forms.retain(|x| x != id);
        self.write(&next)?;
        *state = next;
        Ok(())
    }

    pub(crate) fn removed_bundled(&self) -> Vec<String> {
        self.state.locked().removed_bundled.clone()
    }

    pub(crate) fn set_removed_bundled(&self, id: &str, removed: bool) -> Result<()> {
        let mut state = self.state.locked();
        let mut next = state.clone();
        next.removed_bundled.retain(|x| x != id);
        if removed {
            next.removed_bundled.push(id.to_owned());
        }
        if next.removed_bundled == state.removed_bundled {
            return Ok(());
        }
        self.write(&next)?;
        *state = next;
        Ok(())
    }

    /// Write to a temporary file in the same folder, then rename it over the real one.
    fn write(&self, stored: &Stored) -> Result<()> {
        let tmp = self.path.with_extension("json.tmp");
        let text = stored
            .to_json()
            .and_then(|json| serde_json::to_string_pretty(&json))
            .map_err(|e| Error::io("write the settings file", e.into()))?;
        std::fs::write(&tmp, text).map_err(|e| Error::io("write the settings file", e))?;
        std::fs::rename(&tmp, &self.path).map_err(|e| Error::io("save the settings file", e))
    }
}
