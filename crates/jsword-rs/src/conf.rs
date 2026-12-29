//! SWORD module configuration (`mods.d/*.conf`) parsing.
//!
//! Follows Java `JSword`'s `ConfigEntryTable` and `ConfigEntryType`: keys are
//! case-sensitive, a few keys repeat (`Feature`, `GlobalOptionFilter`, `History_x.y`,
//! `Obsoletes`), only some keys allow values continued over several lines, unknown
//! keys are kept as extras, and values from a fixed list are normalised to the listed
//! spelling. Values that `JSword` would drop are dropped here too, and a warning is
//! recorded instead of a log line.
//!
//! Decoding: `JSword` reads every conf file as UTF-8 and replaces invalid bytes. This
//! port does the same (the documented fallback), and records a warning, so a module
//! is never skipped because of one stray Latin-1 byte.

use std::collections::BTreeMap;

/// How a known key behaves. Mirrors `ConfigEntryType`.
struct KeySpec {
    name: &'static str,
    /// Allowed spellings (case-insensitive match, stored in the listed spelling).
    picks: Option<&'static [&'static str]>,
    /// Default when the key is absent or its value was dropped.
    default: Option<&'static str>,
    repeat: bool,
    continuation: bool,
    synthetic: bool,
    check: Check,
}

#[derive(Clone, Copy, PartialEq)]
enum Check {
    None,
    Int,
    Version,
    SwordDate,
    CopyrightDate,
    Versification,
}

const fn k(name: &'static str) -> KeySpec {
    KeySpec {
        name,
        picks: None,
        default: None,
        repeat: false,
        continuation: false,
        synthetic: false,
        check: Check::None,
    }
}

const CATEGORIES: &[&str] = &[
    "Other",
    "Daily Devotional",
    "Glossaries",
    "Cults / Unorthodox / Questionable Material",
    "Essays",
    "Maps",
    "Images",
    "Biblical Texts",
    "Commentaries",
    "Lexicons / Dictionaries",
    "Generic Books",
];

const MOD_DRV: &[&str] = &[
    "RawText",
    "zText",
    "zText4",
    "RawCom",
    "RawCom4",
    "zCom",
    "zCom4",
    "HREFCom",
    "RawFiles",
    "RawLD",
    "RawLD4",
    "zLD",
    "RawGenBook",
];

const VERSIFICATIONS_PICKS: &[&str] = &[
    "Catholic",
    "Catholic2",
    "German",
    "KJV",
    "KJVA",
    "LXX",
    "Leningrad",
    "Luther",
    "MT",
    "NRSV",
    "NRSVA",
    "Orthodox",
    "Synodal",
    "SynodalProt",
    "Vulg",
];

const GLOBAL_OPTION_FILTERS: &[&str] = &[
    "GBFStrongs",
    "GBFFootnotes",
    "GBFMorph",
    "GBFHeadings",
    "GBFRedLetterWords",
    "GBFScripref",
    "ThMLStrongs",
    "ThMLFootnotes",
    "ThMLScripref",
    "ThMLMorph",
    "ThMLHeadings",
    "ThMLVariants",
    "ThMLLemma",
    "UTF8Cantillation",
    "UTF8GreekAccents",
    "UTF8HebrewPoints",
    "OSISStrongs",
    "OSISFootnotes",
    "OSISScripref",
    "OSISMorph",
    "OSISHeadings",
    "OSISVariants",
    "OSISRedLetterWords",
    "OSISLemma",
    "OSISRuby",
    "OSISGlosses",
    "OSISXlit",
    "OSISEnum",
    "OSISReferenceLinks",
];

const FEATURES: &[&str] = &[
    "StrongsNumbers",
    "GreekDef",
    "HebrewDef",
    "GreekParse",
    "HebrewParse",
    "DailyDevotion",
    "Glossary",
    "Images",
    "NoParagraphs",
];

const LICENSES: &[&str] = &[
    "Public Domain",
    "Copyrighted",
    "Copyrighted; Free non-commercial distribution",
    "Copyrighted; Permission to distribute granted to CrossWire",
    "Copyrighted; Freely distributable",
    "Copyrighted; Permission granted to distribute non-commercially in SWORD format",
    "GFDL",
    "GPL",
    "Creative Commons: by-nc-nd",
    "Creative Commons: by-nc-sa",
    "Creative Commons: by-nc",
    "Creative Commons: by-nd",
    "Creative Commons: by-sa",
    "Creative Commons: by",
    "Creative Commons: CC0",
];

static KEYS: &[KeySpec] = &[
    KeySpec {
        synthetic: true,
        ..k("Initials")
    },
    KeySpec { ..k("DataPath") },
    k("Description"),
    KeySpec {
        picks: Some(MOD_DRV),
        ..k("ModDrv")
    },
    KeySpec {
        picks: Some(&["LZSS", "ZIP", "GZIP", "BZIP2", "XZ"]),
        default: Some("LZSS"),
        ..k("CompressType")
    },
    KeySpec {
        picks: Some(&["BOOK", "CHAPTER", "VERSE"]),
        default: Some("CHAPTER"),
        ..k("BlockType")
    },
    KeySpec {
        default: Some("200"),
        check: Check::Int,
        ..k("BlockCount")
    },
    KeySpec {
        picks: Some(&["TreeKey", "VerseKey"]),
        default: Some("TreeKey"),
        ..k("KeyType")
    },
    k("CipherKey"),
    KeySpec {
        picks: Some(VERSIFICATIONS_PICKS),
        default: Some("KJV"),
        check: Check::Versification,
        ..k("Versification")
    },
    KeySpec {
        picks: Some(GLOBAL_OPTION_FILTERS),
        repeat: true,
        ..k("GlobalOptionFilter")
    },
    KeySpec {
        picks: Some(&["LtoR", "RtoL", "bidi"]),
        default: Some("LtoR"),
        ..k("Direction")
    },
    KeySpec {
        picks: Some(&["Plaintext", "GBF", "ThML", "OSIS", "TEI"]),
        default: Some("Plaintext"),
        ..k("SourceType")
    },
    KeySpec {
        picks: Some(&["Latin-1", "UTF-8"]),
        default: Some("Latin-1"),
        ..k("Encoding")
    },
    KeySpec {
        default: Some("1"),
        check: Check::Int,
        ..k("DisplayLevel")
    },
    k("Font"),
    KeySpec {
        picks: Some(&["true", "false"]),
        default: Some("true"),
        ..k("OSISqToTick")
    },
    KeySpec {
        picks: Some(FEATURES),
        repeat: true,
        ..k("Feature")
    },
    k("GlossaryFrom"),
    k("GlossaryTo"),
    k("Abbreviation"),
    KeySpec {
        continuation: true,
        ..k("About")
    },
    KeySpec {
        default: Some("1.0"),
        check: Check::Version,
        ..k("Version")
    },
    KeySpec {
        repeat: true,
        ..k("History")
    },
    KeySpec {
        default: Some("1.5.1a"),
        ..k("MinimumVersion")
    },
    KeySpec {
        picks: Some(CATEGORIES),
        default: Some("Other"),
        ..k("Category")
    },
    k("LCSH"),
    KeySpec {
        default: Some("en"),
        ..k("Lang")
    },
    KeySpec {
        check: Check::Int,
        ..k("InstallSize")
    },
    KeySpec {
        check: Check::SwordDate,
        ..k("SwordVersionDate")
    },
    KeySpec {
        repeat: true,
        ..k("Obsoletes")
    },
    k("OSISVersion"),
    KeySpec {
        continuation: true,
        ..k("Copyright")
    },
    k("CopyrightHolder"),
    KeySpec {
        check: Check::CopyrightDate,
        ..k("CopyrightDate")
    },
    KeySpec {
        continuation: true,
        ..k("CopyrightNotes")
    },
    KeySpec {
        continuation: true,
        ..k("CopyrightContactName")
    },
    KeySpec {
        continuation: true,
        ..k("CopyrightContactNotes")
    },
    KeySpec {
        continuation: true,
        ..k("CopyrightContactAddress")
    },
    k("CopyrightContactEmail"),
    k("ShortPromo"),
    k("ShortCopyright"),
    KeySpec {
        picks: Some(LICENSES),
        default: Some("Public Domain"),
        ..k("DistributionLicense")
    },
    KeySpec {
        continuation: true,
        ..k("DistributionNotes")
    },
    KeySpec {
        continuation: true,
        ..k("TextSource")
    },
    k("UnlockURL"),
    KeySpec {
        continuation: true,
        ..k("DistributionSource")
    },
    k("LocalStripFilter"),
    k("SearchOption"),
    k("Scope"),
    k("BookList"),
    KeySpec {
        synthetic: true,
        ..k("LibraryURL")
    },
    KeySpec {
        synthetic: true,
        ..k("LocationURL")
    },
];

fn spec_for(key: &str) -> Option<&'static KeySpec> {
    // Java: any key that starts with "History" is History (keys like History_1.2).
    if key.starts_with("History") {
        return KEYS.iter().find(|s| s.name == "History");
    }
    KEYS.iter().find(|s| s.name == key)
}

/// Names of the versification systems `JSword` knows. A conf naming another one gets `KJV`.
pub const KNOWN_VERSIFICATIONS: &[&str] = &[
    "Calvin",
    "Catholic",
    "Catholic2",
    "DarbyFr",
    "German",
    "KJV",
    "KJVA",
    "KJVAPlus",
    "LXX",
    "Leningrad",
    "Luther",
    "MT",
    "NRSV",
    "NRSVA",
    "Orthodox",
    "Segond",
    "Synodal",
    "SynodalProt",
    "Vulg",
];

/// The module driver, which decides the file layout and the category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookType {
    RawText,
    ZText,
    ZText4,
    RawCom,
    RawCom4,
    ZCom,
    ZCom4,
    HrefCom,
    RawFiles,
    RawLd,
    RawLd4,
    ZLd,
    RawGenBook,
}

impl BookType {
    #[must_use]
    pub fn from_name(name: &str) -> Option<BookType> {
        Some(match name.to_ascii_lowercase().as_str() {
            "rawtext" => BookType::RawText,
            "ztext" => BookType::ZText,
            "ztext4" => BookType::ZText4,
            "rawcom" => BookType::RawCom,
            "rawcom4" => BookType::RawCom4,
            "zcom" => BookType::ZCom,
            "zcom4" => BookType::ZCom4,
            "hrefcom" => BookType::HrefCom,
            "rawfiles" => BookType::RawFiles,
            "rawld" => BookType::RawLd,
            "rawld4" => BookType::RawLd4,
            "zld" => BookType::ZLd,
            "rawgenbook" => BookType::RawGenBook,
            _ => return None,
        })
    }

    /// The category `JSword` gives this driver (`BookCategory` name).
    #[must_use]
    pub fn category(self) -> &'static str {
        match self {
            BookType::RawText | BookType::ZText | BookType::ZText4 => "Biblical Texts",
            BookType::RawCom
            | BookType::RawCom4
            | BookType::ZCom
            | BookType::ZCom4
            | BookType::HrefCom
            | BookType::RawFiles => "Commentaries",
            BookType::RawLd | BookType::RawLd4 | BookType::ZLd => "Lexicons / Dictionaries",
            BookType::RawGenBook => "Generic Books",
        }
    }
}

#[derive(Debug, Clone, Default)]
struct Entry {
    value: Option<String>,
    values: Option<Vec<String>>,
}

/// A parsed module configuration.
#[derive(Debug, Clone)]
pub struct Conf {
    /// File name without `.conf`, used as the module's name when the file has no `[Name]` line.
    pub internal: String,
    /// The module id, from the `[Name]` line.
    pub initials: String,
    known: BTreeMap<&'static str, Entry>,
    extras: BTreeMap<String, Vec<String>>,
    /// Problems found while parsing (`JSword` logs these).
    pub warnings: Vec<String>,
    /// The `Versification` the file names when it is not a known one; KJV is used instead.
    pub unknown_versification: Option<String>,
    /// False when `JSword` would not offer the module (no `ModDrv`, or an unknown driver).
    pub supported: bool,
    pub book_type: Option<BookType>,
    /// Category was "Cults / Unorthodox / Questionable Material".
    pub questionable: bool,
}

// ---- helpers that mirror Java's String and BufferedReader behaviour ----

/// Java `String.trim()`: removes every char <= U+0020 at both ends.
fn jtrim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

/// Java `BufferedReader.readLine()`: splits on `\n`, `\r` or `\r\n`.
fn java_lines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut start = 0;
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        if c == b'\n' || c == b'\r' {
            // A line break is one byte, so both ends are between characters.
            out.push(s.get(start..i).unwrap_or_default());
            if c == b'\r' && b.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
            start = i + 1;
        }
        i += 1;
    }
    if let Some(last) = s.get(start..).filter(|rest| !rest.is_empty()) {
        out.push(last);
    }
    out
}

fn is_java_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r')
}

/// `^([A-Za-z0-9_.]+)\s*=\s*(.*)$`
fn split_key_value(line: &str) -> Option<(&str, &str)> {
    let key_end = line
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
        .unwrap_or(line.len());
    let (key, rest) = line.split_at_checked(key_end)?;
    if key.is_empty() {
        return None;
    }
    let rest = rest.trim_start_matches(is_java_space).strip_prefix('=')?;
    Some((key, rest.trim_start_matches(is_java_space)))
}

fn valid_version(v: &str) -> bool {
    // ^(\d+)(?:.(\d+))?(?:.(\d+))?(?:.(\d+))?$  where the separators are any one char
    let chars: Vec<char> = v.chars().collect();
    let mut i = 0;
    let digits = |i: &mut usize| -> bool {
        let s = *i;
        while chars.get(*i).is_some_and(char::is_ascii_digit) {
            *i += 1;
        }
        *i > s
    };
    if !digits(&mut i) {
        return false;
    }
    for _ in 0..3 {
        if i == chars.len() {
            return true;
        }
        i += 1; // any one character
        if !digits(&mut i) {
            return false;
        }
    }
    i == chars.len()
}

fn all_digits(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit())
}

fn valid_sword_date(v: &str) -> bool {
    let p: Vec<&str> = v.split('-').collect();
    matches!(p.as_slice(), [year, month, day]
        if all_digits(year, 4) && all_digits(month, 2) && all_digits(day, 2))
}

fn valid_copyright_date(v: &str) -> bool {
    // \d{4}(\s*-\s*\d{4})?(\s*,\s*\d{4}(\s*-\s*\d{4})?)*
    let b = v.as_bytes();
    let mut i = 0;
    let ws = |i: &mut usize| {
        while b.get(*i).is_some_and(|&c| is_java_space(c as char)) {
            *i += 1;
        }
    };
    let year = |i: &mut usize| -> bool {
        if b.get(*i..*i + 4)
            .is_some_and(|y| y.iter().all(u8::is_ascii_digit))
        {
            *i += 4;
            true
        } else {
            false
        }
    };
    // year with an optional range; leaves `i` after what it consumed
    let item = |i: &mut usize| -> bool {
        if !year(i) {
            return false;
        }
        let save = *i;
        ws(i);
        if b.get(*i) == Some(&b'-') {
            *i += 1;
            ws(i);
            if year(i) {
                return true;
            }
        }
        *i = save;
        true
    };
    if !item(&mut i) {
        return false;
    }
    loop {
        let save = i;
        ws(&mut i);
        if b.get(i) == Some(&b',') {
            i += 1;
            ws(&mut i);
            if item(&mut i) {
                continue;
            }
        }
        i = save;
        break;
    }
    i == b.len()
}

impl Conf {
    /// Parse a conf file. `internal` is the file name without `.conf`.
    /// `root_config` is true for a module's own conf (adjusts `DataPath`, Lang, category).
    #[must_use]
    pub fn parse(internal: &str, bytes: &[u8]) -> Conf {
        let mut warnings = Vec::new();
        let text = if let Ok(t) = std::str::from_utf8(bytes) {
            std::borrow::Cow::Borrowed(t)
        } else {
            warnings.push(format!(
                "{internal}: configuration is not valid UTF-8; invalid bytes replaced with U+FFFD (as Java JSword does)"
            ));
            String::from_utf8_lossy(bytes)
        };
        let mut conf = Conf {
            internal: internal.to_string(),
            initials: String::new(),
            known: BTreeMap::new(),
            extras: BTreeMap::new(),
            warnings,
            unknown_versification: None,
            supported: true,
            book_type: None,
            questionable: false,
        };
        let mut reader = Reader {
            lines: java_lines(&text),
            pos: 0,
            readahead: None,
        };
        conf.load_initials(&mut reader);
        conf.load_contents(&mut reader);
        conf.adjust_data_path();
        conf.adjust_language();
        conf.adjust_book_type();
        conf.adjust_name();
        conf
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "every caller builds the message to hand it over"
    )]
    fn warn(&mut self, m: String) {
        let internal = &self.internal;
        self.warnings.push(format!("{internal}: {m}"));
    }

    fn load_initials(&mut self, r: &mut Reader<'_>) {
        let mut initials: Option<String> = None;
        while let Some(line) = r.advance() {
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                initials = Some(name.to_string());
                break;
            }
        }
        let initials = if let Some(i) = initials {
            i
        } else {
            self.warn("malformed conf file: no initials found, using the file name".into());
            self.internal.clone()
        };
        self.initials = initials;
    }

    fn load_contents(&mut self, r: &mut Reader<'_>) {
        while let Some(line) = r.advance() {
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = split_key_value(&line) else {
                self.warn(format!("expected to see '=' : {line}"));
                continue;
            };
            let value = jtrim(value);
            if value.is_empty() && key != "CipherKey" {
                self.warn(format!("ignoring empty entry: {line}"));
                continue;
            }
            let spec = spec_for(key);
            // Which entry receives the value: Some(spec) known key, None extra key.
            let mut target_known = false;
            match spec {
                None => {
                    // Java makes a fresh entry for every extra key, so a repeat replaces the earlier one.
                    self.extras.insert(key.to_string(), Vec::new());
                    self.warn(format!("extra entry {key}"));
                }
                Some(s) if s.synthetic => {
                    self.warn(format!("ignoring unexpected entry {}", s.name));
                }
                Some(s) => {
                    self.known.entry(s.name).or_default();
                    target_known = true;
                }
            }
            let allows_cont = spec.is_none_or(|s| s.continuation);
            let mut buf = String::from(value);
            self.get_continuation(r, key, allows_cont, &mut buf);

            let mut value = buf;
            if let Some(s) = spec {
                if s.name == "History" {
                    // Java: key.substring(pos + 1) + ' ' + value; indexOf == -1 gives the whole key.
                    let prefix = key.split_once('_').map_or(key, |(_, rest)| rest);
                    value = format!("{prefix} {value}");
                }
            }
            match spec {
                None => {
                    // an extra (type null) entry may repeat, so its values are a list
                    self.extras.entry(key.to_string()).or_default().push(value);
                }
                Some(s) if target_known => self.add_value(s, value),
                Some(_) => {}
            }
        }
    }

    fn get_continuation(&mut self, r: &mut Reader<'_>, key: &str, allows: bool, buf: &mut String) {
        while let Some(line) = r.advance() {
            let expected = buf.ends_with('\\');
            if expected {
                buf.pop();
            }
            if split_key_value(&line).is_some() {
                if expected {
                    self.warn(format!("continuation followed by key for {key}: {line}"));
                }
                r.backup(line);
                break;
            } else if !expected {
                self.warn(format!(
                    "line without previous continuation for {key}: {line}"
                ));
            }
            if allows {
                if expected {
                    buf.push('\n');
                }
                buf.push_str(&line);
            } else {
                self.warn(format!(
                    "ignoring unexpected additional line for {key}: {line}"
                ));
            }
        }
    }

    fn add_value(&mut self, spec: &'static KeySpec, raw: String) {
        // filter: normalise to the listed spelling
        let mut v = raw;
        if let Some(picks) = spec.picks {
            if !picks.iter().any(|p| *p == v) {
                if let Some(p) = picks
                    .iter()
                    .find(|p| p.eq_ignore_ascii_case(&v) || p.to_lowercase() == v.to_lowercase())
                {
                    v = (*p).to_string();
                }
            }
        }
        let allowed = |v: &str| -> bool {
            if let Some(picks) = spec.picks {
                return picks.iter().any(|p| p.to_lowercase() == v.to_lowercase());
            }
            match spec.check {
                Check::Int => v.parse::<i32>().is_ok(),
                Check::Version => valid_version(v),
                Check::SwordDate => valid_sword_date(v),
                Check::CopyrightDate => valid_copyright_date(v),
                _ => true,
            }
        };
        // CrossWire has versions with a closing dot (`4.1.`). JSword drops them as invalid, so an
        // update to one would never be offered.
        if spec.check == Check::Version {
            if let Some(cut) = v.strip_suffix('.').filter(|cut| valid_version(cut)) {
                v = cut.to_string();
            }
        }
        let mut msg = None;
        {
            let entry = self.known.entry(spec.name).or_default();
            if spec.repeat {
                let values = entry.values.get_or_insert_with(Vec::new);
                if allowed(&v) {
                    values.push(v);
                } else {
                    msg = Some(format!(
                        "ignoring unknown config value for {}: {v}",
                        spec.name
                    ));
                }
            } else if entry.value.is_some() {
                msg = Some(format!(
                    "ignoring unexpected additional entry for {}: {v}",
                    spec.name
                ));
            } else if spec.check == Check::Versification {
                if KNOWN_VERSIFICATIONS.contains(&v.as_str()) {
                    entry.value = Some(v);
                } else {
                    msg = Some(format!(
                        "configured versification {v} is unknown, using default KJV"
                    ));
                    entry.value = spec.default.map(str::to_string);
                    self.unknown_versification = Some(v);
                }
            } else if !allowed(&v) {
                msg = Some(format!(
                    "ignoring unknown config value for {}: {v}",
                    spec.name
                ));
            } else {
                entry.value = Some(v);
            }
        }
        if let Some(m) = msg {
            self.warn(m);
        }
    }

    fn adjust_data_path(&mut self) {
        let dp = self.get("DataPath").unwrap_or("").to_string();
        let dp = dp.strip_prefix("./").unwrap_or(&dp).to_string();
        self.set("DataPath", dp);
    }

    /// Drop what only explains or echoes the file (warnings and unlisted keys), for a caller that
    /// keeps many confs from an untrusted source.
    pub fn forget_extras(&mut self) {
        self.warnings = Vec::new();
        self.extras = BTreeMap::new();
    }

    fn set(&mut self, key: &'static str, value: String) {
        self.known.insert(
            key,
            Entry {
                value: Some(value),
                values: None,
            },
        );
    }

    fn adjust_language(&mut self) {
        let mut lang = if let Some(l) = self.known.get("Lang").and_then(|e| e.value.clone()) {
            l
        } else {
            self.warn("setting default lang: assuming Lang=en".into());
            "en".to_string()
        };
        self.set("Lang", lang.clone());
        let from = self.known.get("GlossaryFrom").and_then(|e| e.value.clone());
        let to = self.known.get("GlossaryTo").and_then(|e| e.value.clone());
        if from.is_some() || to.is_some() {
            let from = from.unwrap_or_else(|| {
                self.warn("missing GlossaryFrom, assuming it equals Lang".into());
                lang.clone()
            });
            self.set("GlossaryFrom", from.clone());
            let to = to.unwrap_or_else(|| {
                self.warn("missing GlossaryTo, assuming en".into());
                "en".to_string()
            });
            self.set("GlossaryTo", to.clone());
            if from != lang && to != lang {
                self.warn("data error: neither GlossaryFrom nor GlossaryTo match Lang".into());
            } else if from != lang {
                lang = from;
                self.set("Lang", lang);
            }
        }
    }

    fn adjust_book_type(&mut self) {
        let category = self.get("Category").unwrap_or("Other").to_string();
        self.questionable = category == "Cults / Unorthodox / Questionable Material";
        let Some(drv) = self.get("ModDrv").map(str::to_string) else {
            self.warn("book not supported: malformed conf file, no ModDrv found".into());
            self.supported = false;
            return;
        };
        let v11n = self.get("Versification").unwrap_or("KJV").to_string();
        self.set("Versification", v11n);
        let Some(bt) = BookType::from_name(&drv) else {
            self.warn("book not supported: no book type found".into());
            self.supported = false;
            return;
        };
        self.book_type = Some(bt);
        let mut cat = category;
        if cat == "Other" || cat == "Cults / Unorthodox / Questionable Material" {
            cat = bt.category().to_string();
        }
        self.set("Category", cat);
    }

    fn adjust_name(&mut self) {
        if self
            .known
            .get("Description")
            .is_none_or(|e| e.value.is_none())
        {
            self.warn("malformed conf file: no Description found, using the file name".into());
            let i = self.internal.clone();
            self.set("Description", i);
        }
    }

    // ---- public access ----

    /// The single value of a known key (or its default). `None` if the key has no value and no default.
    /// For repeated keys use [`Conf::get_all`].
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        let spec = KEYS.iter().find(|s| s.name == key)?;
        if key == "Initials" {
            return Some(&self.initials);
        }
        match self.known.get(spec.name).and_then(|e| e.value.as_deref()) {
            Some(v) => Some(v),
            None => spec.default,
        }
    }

    /// The value `JSword`'s `getProperty(String)` returns: lists joined with a newline, defaults filled
    /// in for keys that were seen, extras included. `None` if the key is not held.
    pub fn property(&self, key: &str) -> Option<String> {
        if key == "Initials" {
            return Some(self.initials.clone());
        }
        if let Some(e) = self.known.get(key) {
            if let Some(v) = &e.value {
                return Some(v.clone());
            }
            if let Some(vs) = &e.values {
                return Some(vs.join("\n"));
            }
            return KEYS
                .iter()
                .find(|s| s.name == key)
                .and_then(|s| s.default)
                .map(str::to_string);
        }
        self.extras.get(key).map(|v| v.join("\n"))
    }

    /// Names of every property [`Conf::property`] holds, sorted.
    #[must_use]
    pub fn property_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = vec!["Initials".to_string()];
        for k in self.known.keys() {
            if self.property(k).is_some() {
                keys.push((*k).to_string());
            }
        }
        for k in self.extras.keys() {
            keys.push(k.clone());
        }
        keys.sort();
        keys.dedup();
        keys
    }

    /// All values of a repeated key, in file order. Empty if absent.
    #[must_use]
    pub fn get_all(&self, key: &str) -> &[String] {
        self.known
            .get(key)
            .and_then(|e| e.values.as_deref())
            .unwrap_or(&[])
    }

    /// Whether the key appears in the file (with a kept value).
    #[must_use]
    pub fn has(&self, key: &str) -> bool {
        self.known
            .get(key)
            .is_some_and(|e| e.value.is_some() || e.values.is_some())
    }

    /// A key `JSword` does not use. Values in file order (a repeated extra key keeps only its last line).
    #[must_use]
    pub fn extra(&self, key: &str) -> Option<&[String]> {
        self.extras.get(key).map(std::vec::Vec::as_slice)
    }

    pub fn extras(&self) -> impl Iterator<Item = (&str, &[String])> {
        self.extras.iter().map(|(k, v)| (k.as_str(), v.as_slice()))
    }

    /// `CipherKey` is present: the module is enciphered.
    #[must_use]
    pub fn is_enciphered(&self) -> bool {
        self.known.contains_key("CipherKey")
    }

    /// `CipherKey` is present but empty: locked, and no key was supplied.
    #[must_use]
    pub fn is_locked(&self) -> bool {
        self.known
            .get("CipherKey")
            .is_some_and(|e| e.value.as_deref().unwrap_or("").is_empty())
    }

    #[must_use]
    pub fn cipher_key(&self) -> Option<&str> {
        self.known.get("CipherKey").and_then(|e| e.value.as_deref())
    }

    /// The module's data path with the leading `./` removed (`JSword`'s adjusted `DataPath`).
    #[must_use]
    pub fn data_path(&self) -> &str {
        self.get("DataPath").unwrap_or("")
    }

    /// Character set used for module data: `WINDOWS-1252` or `UTF-8` (as `JSword`'s `getBookCharset`).
    #[must_use]
    pub fn book_charset(&self) -> &'static str {
        if self.get("Encoding") == Some("UTF-8") {
            "UTF-8"
        } else {
            "WINDOWS-1252"
        }
    }
}

struct Reader<'a> {
    lines: Vec<&'a str>,
    pos: usize,
    readahead: Option<String>,
}

impl Reader<'_> {
    /// Next non-blank, non-comment line, trimmed. Mirrors `ConfigEntryTable.advance`.
    fn advance(&mut self) -> Option<String> {
        if let Some(l) = self.readahead.take() {
            return Some(l);
        }
        while let Some(line) = self.lines.get(self.pos) {
            let t = jtrim(line);
            self.pos += 1;
            if !t.is_empty() && !t.starts_with('#') {
                return Some(t.to_string());
            }
        }
        None
    }

    fn backup(&mut self, line: String) {
        if !line.is_empty() {
            self.readahead = Some(line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_keys_are_kept() {
        let c = Conf::parse(
            "t",
            b"[T]\nDescription=x\nModDrv=zText\nGlobalOptionFilter=OSISStrongs\nGlobalOptionFilter=OSISMorph\nFeature=StrongsNumbers\nFeature=NoParagraphs\n",
        );
        assert_eq!(
            c.get_all("GlobalOptionFilter"),
            ["OSISStrongs", "OSISMorph"]
        );
        assert_eq!(c.get_all("Feature"), ["StrongsNumbers", "NoParagraphs"]);
        assert_eq!(c.book_type, Some(BookType::ZText));
        assert_eq!(c.get("Category"), Some("Biblical Texts"));
    }

    #[test]
    fn continuation_joins_as_java_does() {
        // a trailing backslash continues with a newline; a line without one is joined directly
        let c = Conf::parse("t", b"[T]\nAbout=one\\\ntwo\nthree\nLang=en\n");
        assert_eq!(c.get("About"), Some("one\ntwothree"));
        assert_eq!(c.get("Lang"), Some("en"));
    }

    #[test]
    fn non_continuation_key_ignores_extra_lines() {
        let c = Conf::parse("t", b"[T]\nDescription=a\nmore\nLang=en\n");
        assert_eq!(c.get("Description"), Some("a"));
    }

    #[test]
    fn unknown_key_is_kept() {
        let c = Conf::parse("t", b"[T]\nDescription=a\nModDrv=zText\nStrangeKey=v\n");
        assert_eq!(c.extra("StrangeKey"), Some(&["v".to_string()][..]));
    }

    #[test]
    fn invalid_utf8_still_parses_with_a_warning() {
        let c = Conf::parse(
            "t",
            b"[T]\nDescription=a\nModDrv=zText\nCopyright=\xA9 1999\n",
        );
        assert!(c.get("Copyright").unwrap().contains('\u{FFFD}'));
        assert!(c.warnings.iter().any(|w| w.contains("not valid UTF-8")));
    }

    #[test]
    fn data_path_loses_dot_slash_and_defaults_apply() {
        let c = Conf::parse(
            "t",
            b"[T]\nDataPath=./modules/texts/ztext/t/\nModDrv=zText\nDescription=d\n",
        );
        assert_eq!(c.data_path(), "modules/texts/ztext/t/");
        assert_eq!(c.get("Versification"), Some("KJV"));
        assert_eq!(c.get("BlockType"), Some("CHAPTER"));
        assert_eq!(c.book_charset(), "WINDOWS-1252");
    }

    #[test]
    fn unknown_versification_falls_back_to_kjv() {
        let c = Conf::parse(
            "t",
            b"[T]\nModDrv=zText\nDescription=d\nVersification=Nope\n",
        );
        assert_eq!(c.get("Versification"), Some("KJV"));
    }

    #[test]
    fn no_moddrv_is_unsupported() {
        let c = Conf::parse("t", b"[T]\nDescription=d\n");
        assert!(!c.supported);
    }

    #[test]
    fn cipher_key_empty_means_locked() {
        let c = Conf::parse("t", b"[T]\nModDrv=zText\nDescription=d\nCipherKey=\n");
        assert!(c.is_enciphered() && c.is_locked());
    }
}
