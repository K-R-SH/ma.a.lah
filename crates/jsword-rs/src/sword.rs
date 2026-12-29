//! Reading SWORD module data: raw and compressed Bibles and commentaries, raw and
//! compressed dictionaries. A port of `JSword`'s `RawBackend`, `ZVerseBackend`,
//! `ZVerse4Backend`, `RawLDBackend` and `ZLDBackend`.
//!
//! All files are read through [`Storage`]. Text comes back as decoded `String`s (see
//! [`crate::text::decode`] for the replacement rule) and, for verses, also as raw bytes.

use crate::compress::Compression;
use crate::conf::{BookType, Conf};
use crate::error::{Error, Result};
use crate::module::ModuleInfo;
use crate::reference::VerseKey;
use crate::storage::Storage;
use crate::text::{decode, java_cmp, java_trim};
use crate::versification::{Testament, Versification};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Debug, Clone, Copy)]
enum Kind {
    /// `RawText`, `RawCom`, `RawCom4`, `HREFCom`: `ot`/`nt` data with `.vss` index.
    Raw { datasize: usize },
    /// zText, zCom (and the 4-byte variants): block files `ot.bz[svz]`.
    ZVerse { block: char, wide: bool },
    /// `RawLD`, `RawLD4`: `.idx` and `.dat`.
    RawLd { datasize: usize },
    /// zLD: `.idx`, `.dat`, `.zdx`, `.zdt`.
    ZLd,
}

/// How a module's verse text is turned into a document tree.
enum Markup {
    Osis,
    Plain,
    Thml,
}

impl Markup {
    fn document(&self, raw: &str, key: &VerseKey) -> crate::osis::Document {
        match self {
            Markup::Osis => crate::osis::parse(raw),
            Markup::Plain => crate::osis::plain_text_document(raw),
            Markup::Thml => crate::thml::parse(raw, key),
        }
    }
}

/// A source type that means plain text. A module with none is plain text, as in `JSword`.
fn is_plain_text(source: &str) -> bool {
    source.is_empty()
        || source.eq_ignore_ascii_case("Plain")
        || source.eq_ignore_ascii_case("Plaintext")
}

/// Why a module with this configuration could not be read, judged from its conf file alone, so a
/// module can be judged before it is downloaded. It states the same limits [`Module::open`] and the
/// readers enforce, and changes with them.
#[must_use]
pub fn unreadable(conf: &Conf) -> Option<Unreadable> {
    if conf.is_locked() {
        return Some(Unreadable::NeedsKey);
    }
    // Stricter than `Module::open`, which reads any unknown name as KJV. `SynodalP` is the
    // exception: eBible.org uses it for Bibles that read correctly that way.
    if conf
        .unknown_versification
        .as_deref()
        .is_some_and(|v| v != "SynodalP")
    {
        return Some(Unreadable::Format);
    }
    let Some(bt) = conf.book_type else {
        return Some(Unreadable::Format);
    };
    let source = conf.get("SourceType").unwrap_or("").trim();
    let tei = source.eq_ignore_ascii_case("TEI") || source.eq_ignore_ascii_case("OSIS");
    let bible = source.eq_ignore_ascii_case("OSIS") || is_plain_text(source);
    // ThML is read, but offered only for commentaries: no ThML Bible has been compared with JSword.
    let commentary = bible || source.eq_ignore_ascii_case("ThML");
    let (packed, markup_read) = match bt {
        BookType::RawText => (false, bible),
        BookType::RawCom | BookType::RawCom4 | BookType::HrefCom => (false, commentary),
        BookType::ZText | BookType::ZText4 => (true, bible),
        BookType::ZCom | BookType::ZCom4 => (true, commentary),
        BookType::RawLd | BookType::RawLd4 => (false, tei || is_plain_text(source)),
        BookType::ZLd => (true, tei || is_plain_text(source)),
        BookType::RawFiles | BookType::RawGenBook => return Some(Unreadable::Format),
    };
    let compression_read = !packed
        || matches!(
            Compression::from_name(conf.get("CompressType").unwrap_or("LZSS")),
            Some(Compression::Zip | Compression::Gzip | Compression::Lzss)
        );
    let versification_known =
        Versification::by_name(conf.get("Versification").unwrap_or("KJV")).is_some();
    // A module enciphered with a key it carries cannot be deciphered yet either.
    let readable = markup_read && compression_read && versification_known && !conf.is_enciphered();
    (!readable).then_some(Unreadable::Format)
}

/// What [`unreadable`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    /// Locked: it needs a cipher key.
    NeedsKey,
    /// A driver, markup, compression or versification that is not read yet.
    Format,
}

/// An opened module. Cheap to keep around; it holds the storage and a one-block cache.
pub struct Module {
    conf: Conf,
    storage: Arc<dyn Storage>,
    v11n: &'static Versification,
    kind: Kind,
    /// Data path without the trailing slash.
    prefix: String,
    charset: &'static str,
    compression: Option<Compression>,
    cache: Mutex<Option<CachedBlock>>,
}

struct CachedBlock {
    testament: Option<Testament>,
    block: u64,
    data: Vec<u8>,
}

impl std::fmt::Debug for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Module")
            .field("id", &self.conf.initials)
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

/// The little-endian number at `at`. Callers check the record's length first; past the end it is 0.
fn le32(d: &[u8], at: usize) -> u32 {
    bytes(d, at).map_or(0, u32::from_le_bytes)
}

fn le16(d: &[u8], at: usize) -> u32 {
    u32::from(bytes(d, at).map_or(0, u16::from_le_bytes))
}

fn bytes<const N: usize>(d: &[u8], at: usize) -> Option<[u8; N]> {
    d.get(at..)?.first_chunk().copied()
}

impl Module {
    /// Open a module found by [`crate::module::discover`].
    ///
    /// Fails when the module's driver is not supported, or when its data folder or files are missing
    /// (`JSword` does not offer such a module either).
    pub fn open(storage: Arc<dyn Storage>, info: &ModuleInfo) -> Result<Module> {
        let conf = info.conf.clone();
        let id = conf.initials.clone();
        let Some(bt) = conf.book_type else {
            return Err(Error::Unsupported {
                module: id,
                what: "no ModDrv, or an unknown one".into(),
            });
        };
        let v11n = Versification::by_name(conf.get("Versification").unwrap_or("KJV")).ok_or_else(
            || Error::Unsupported {
                module: id.clone(),
                what: "unknown versification".into(),
            },
        )?;
        let kind = match bt {
            BookType::RawText | BookType::RawCom | BookType::HrefCom => Kind::Raw { datasize: 2 },
            BookType::RawCom4 => Kind::Raw { datasize: 4 },
            BookType::ZText | BookType::ZCom => Kind::ZVerse {
                block: block_char(&conf),
                wide: false,
            },
            BookType::ZText4 | BookType::ZCom4 => Kind::ZVerse {
                block: block_char(&conf),
                wide: true,
            },
            BookType::RawLd => Kind::RawLd { datasize: 2 },
            BookType::RawLd4 => Kind::RawLd { datasize: 4 },
            BookType::ZLd => Kind::ZLd,
            BookType::RawFiles | BookType::RawGenBook => {
                return Err(Error::Unsupported {
                    module: id,
                    what: format!("driver {bt:?} is not part of M1"),
                })
            }
        };
        let datapath = conf.data_path().to_string();
        let prefix = datapath.trim_end_matches('/').to_string();
        // JSword's setLibrary: a path ending in '/' must be a folder; otherwise the last part may be a
        // file prefix (with a .dat file next to it).
        if datapath.contains('/') {
            let is_dir_path = datapath.ends_with('/');
            if storage.list(&prefix).is_err() {
                if is_dir_path {
                    return Err(Error::data(
                        &id,
                        &datapath,
                        "the module is missing its data files",
                    ));
                }
                if !storage.exists(&format!("{prefix}.dat")) {
                    return Err(Error::data(
                        &id,
                        format!("{prefix}.dat"),
                        "the module is missing its data files",
                    ));
                }
            }
        }
        let charset = conf.book_charset();
        let compression = Compression::from_name(conf.get("CompressType").unwrap_or("LZSS"));
        Ok(Module {
            conf,
            storage,
            v11n,
            kind,
            prefix,
            charset,
            compression,
            cache: Mutex::new(None),
        })
    }

    pub fn id(&self) -> &str {
        &self.conf.initials
    }

    pub fn conf(&self) -> &Conf {
        &self.conf
    }

    pub fn versification(&self) -> &'static Versification {
        self.v11n
    }

    /// True for Bibles and commentaries (verse-keyed), false for dictionaries.
    pub fn is_verse_keyed(&self) -> bool {
        matches!(self.kind, Kind::Raw { .. } | Kind::ZVerse { .. })
    }

    fn check_key(&self) -> Result<()> {
        if self.conf.is_enciphered() {
            if self.conf.is_locked() {
                return Err(Error::KeyNeeded {
                    module: self.id().to_string(),
                });
            }
            return Err(Error::Unsupported {
                module: self.id().to_string(),
                what: "deciphering with a cipher key is not supported yet".into(),
            });
        }
        Ok(())
    }

    fn path(&self, suffix: &str) -> String {
        format!("{}{}", self.prefix, suffix)
    }

    fn read_range(&self, file: &str, offset: u64, len: usize) -> Result<Vec<u8>> {
        self.storage
            .read_range(file, offset, len)
            .map_err(|e| Error::data(self.id(), file, format!("cannot read: {e}")))
    }

    // ---------------------------------------------------------------- verses

    /// Raw bytes of the entry at a versification ordinal. Empty if the module has nothing there.
    pub fn read_ordinal_bytes(&self, ordinal: u32) -> Result<Vec<u8>> {
        self.check_key()?;
        let testament = self.v11n.testament(ordinal);
        let t_ord = u64::from(self.v11n.testament_ordinal(ordinal));
        match self.kind {
            Kind::Raw { datasize } => self.raw_entry(testament, t_ord, datasize),
            Kind::ZVerse { block, wide } => self.z_entry(testament, t_ord, block, wide),
            _ => Err(Error::Unsupported {
                module: self.id().to_string(),
                what: "not a verse-keyed module".into(),
            }),
        }
    }

    /// Decoded text at an ordinal.
    pub fn read_ordinal(&self, ordinal: u32) -> Result<String> {
        Ok(decode(&self.read_ordinal_bytes(ordinal)?, self.charset))
    }

    /// Decoded text of a verse. Verse 0 is the chapter heading; chapter 0 verse 0 is the book introduction.
    /// A reference outside the module's versification is an error.
    pub fn read_verse(&self, osis: &str, chapter: u32, verse: u32) -> Result<String> {
        if !self.v11n.is_valid(osis, chapter, verse) {
            return Err(Error::NoSuchKey(format!(
                "{osis} {chapter}:{verse} does not exist in {}",
                self.v11n.name
            )));
        }
        self.read_ordinal(self.v11n.ordinal(osis, chapter, verse))
    }

    /// The verse as a document tree. OSIS markup is parsed, and a module with no source type,
    /// `Plain` or `Plaintext` is plain text, one text node per line with a line break between lines.
    /// `ThML` is parsed by [`crate::thml`], with this verse as the start of its references. GBF
    /// modules give [`Error::Unsupported`].
    pub fn read_verse_doc(
        &self,
        osis: &str,
        chapter: u32,
        verse: u32,
    ) -> Result<crate::osis::Document> {
        let markup = self.verse_markup()?;
        let raw = self.read_verse(osis, chapter, verse)?;
        // `read_verse` has checked the reference.
        let ordinal = self.v11n.ordinal(osis, chapter, verse);
        Ok(markup.document(&raw, &VerseKey::from_ordinal(self.v11n, ordinal)))
    }

    /// Like [`Module::read_verse_doc`], by versification ordinal.
    pub fn read_ordinal_doc(&self, ordinal: u32) -> Result<crate::osis::Document> {
        let markup = self.verse_markup()?;
        let raw = self.read_ordinal(ordinal)?;
        Ok(markup.document(&raw, &VerseKey::from_ordinal(self.v11n, ordinal)))
    }

    fn verse_markup(&self) -> Result<Markup> {
        let source = self.conf.get("SourceType").unwrap_or("").trim();
        if source.eq_ignore_ascii_case("OSIS") {
            Ok(Markup::Osis)
        } else if source.eq_ignore_ascii_case("ThML") {
            Ok(Markup::Thml)
        } else if is_plain_text(source) {
            Ok(Markup::Plain)
        } else {
            Err(Error::Unsupported {
                module: self.id().to_string(),
                what: format!(
                    "source type {source}: only OSIS, ThML and plain text verses are parsed"
                ),
            })
        }
    }

    fn test_files(testament: Testament) -> &'static str {
        match testament {
            Testament::Old => "ot",
            Testament::New => "nt",
        }
    }

    fn raw_entry(&self, testament: Testament, t_ord: u64, datasize: usize) -> Result<Vec<u8>> {
        let base = self.path(&format!("/{}", Self::test_files(testament)));
        let idx = format!("{base}.vss");
        if !self.storage.exists(&idx) {
            return Ok(Vec::new());
        }
        let entrysize = 4 + datasize;
        let rec = self.read_range(&idx, t_ord * entrysize as u64, entrysize)?;
        if rec.len() < entrysize {
            return Ok(Vec::new());
        }
        let offset = u64::from(le32(&rec, 0));
        let size = if datasize == 2 {
            le16(&rec, 4)
        } else {
            le32(&rec, 4)
        } as usize;
        if size == 0 || size > i32::MAX as usize {
            return Ok(Vec::new());
        }
        let data = self.read_range(&base, offset, size)?;
        if data.len() < size {
            return Err(Error::data(
                self.id(),
                &base,
                format!(
                    "file is shorter than its index expects ({} of {size} bytes at {offset})",
                    data.len()
                ),
            ));
        }
        Ok(data)
    }

    fn z_entry(
        &self,
        testament: Testament,
        t_ord: u64,
        block: char,
        wide: bool,
    ) -> Result<Vec<u8>> {
        let base = self.path(&format!("/{}.{}z", Self::test_files(testament), block));
        let (comp_file, idx_file, text_file) =
            (format!("{base}s"), format!("{base}v"), format!("{base}z"));
        if !self.storage.exists(&comp_file) {
            return Ok(Vec::new());
        }
        let idx_size = if wide { 12 } else { 10 };
        let rec = self.read_range(&idx_file, t_ord * idx_size as u64, idx_size)?;
        if rec.len() < idx_size {
            return Ok(Vec::new());
        }
        let block_num = u64::from(le32(&rec, 0));
        let verse_start = le32(&rec, 4) as usize;
        let verse_size = if wide { le32(&rec, 8) } else { le16(&rec, 8) } as usize;

        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        let hit =
            matches!(&*cache, Some(c) if c.block == block_num && c.testament == Some(testament));
        if !hit {
            let c = self.read_range(&comp_file, block_num * 12, 12)?;
            if c.len() < 12 {
                return Ok(Vec::new());
            }
            let (block_start, block_size, unc_size) = (
                u64::from(le32(&c, 0)),
                le32(&c, 4) as usize,
                le32(&c, 8) as usize,
            );
            let data = self.read_range(&text_file, block_start, block_size)?;
            if data.len() < block_size {
                return Err(Error::data(
                    self.id(),
                    &text_file,
                    format!("file is shorter than its index expects ({} of {block_size} bytes at {block_start})", data.len()),
                ));
            }
            let comp = self.compression.ok_or_else(|| Error::Unsupported {
                module: self.id().to_string(),
                what: format!("unknown CompressType {:?}", self.conf.get("CompressType")),
            })?;
            let unc = comp
                .uncompress(&data, Some(unc_size))
                .map_err(|m| Error::data(self.id(), &text_file, m))?;
            *cache = Some(CachedBlock {
                testament: Some(testament),
                block: block_num,
                data: unc,
            });
        }
        let unc = cache.as_ref().map_or(&[][..], |c| &c.data);
        let Some(entry) = unc.get(verse_start..verse_start + verse_size) else {
            return Err(Error::data(
                self.id(),
                &text_file,
                format!(
                    "entry at {verse_start}+{verse_size} is outside its block of {} bytes",
                    unc.len()
                ),
            ));
        };
        Ok(entry.to_vec())
    }

    /// Ordinals of every entry the module has text for, in order (`JSword`'s `getGlobalKeyList`).
    pub fn entry_ordinals(&self) -> Result<Vec<u32>> {
        let mut set = BTreeSet::new();
        for testament in [Testament::Old, Testament::New] {
            let base = self.path(&format!("/{}", Self::test_files(testament)));
            match self.kind {
                Kind::ZVerse { block, wide } => {
                    let comp = format!("{base}.{block}zs");
                    if !self.storage.exists(&comp) {
                        continue;
                    }
                    let idx_file = format!("{base}.{block}zv");
                    let entry = if wide { 12 } else { 10 };
                    let mut max_index = self.v11n.count(Some(testament)) as usize;
                    if testament == Testament::New {
                        max_index += 1;
                    }
                    let temp = self.read_range(&idx_file, 0, entry * max_index)?;
                    for (n, rec) in temp.chunks_exact(entry).enumerate() {
                        if rec.get(8..10).is_some_and(|size| size != [0, 0]) {
                            set.insert(self.v11n.ordinal_from_testament(
                                testament,
                                u32::try_from(n).unwrap_or(u32::MAX),
                            ));
                        }
                    }
                }
                Kind::Raw { datasize } => {
                    let idx = format!("{base}.vss");
                    if !self.storage.exists(&idx) {
                        continue;
                    }
                    let entry = 4 + datasize;
                    let max_index = self.v11n.count(Some(testament)) as usize - 1;
                    let temp = self.read_range(&idx, 0, entry * max_index)?;
                    for (n, rec) in temp.chunks_exact(entry).enumerate() {
                        if rec.iter().skip(4).take(datasize).any(|&b| b != 0) {
                            set.insert(self.v11n.ordinal_from_testament(
                                testament,
                                u32::try_from(n).unwrap_or(u32::MAX),
                            ));
                        }
                    }
                }
                _ => {
                    return Err(Error::Unsupported {
                        module: self.id().to_string(),
                        what: "not a verse-keyed module".into(),
                    })
                }
            }
        }
        Ok(set.into_iter().collect())
    }

    // ---------------------------------------------------------- dictionaries

    /// Only for dictionaries: [`Module::require_ld`] has turned the other kinds away.
    fn ld_entrysize(&self) -> usize {
        match self.kind {
            Kind::RawLd { datasize } => 4 + datasize,
            _ => 8,
        }
    }

    fn require_ld(&self) -> Result<()> {
        self.check_key()?;
        match self.kind {
            Kind::RawLd { .. } | Kind::ZLd => Ok(()),
            _ => Err(Error::Unsupported {
                module: self.id().to_string(),
                what: "not a dictionary module".into(),
            }),
        }
    }

    /// Number of entries in the dictionary index.
    pub fn cardinality(&self) -> Result<usize> {
        self.require_ld()?;
        let idx = self.path(".idx");
        let len = self
            .storage
            .len(&idx)
            .map_err(|e| Error::data(self.id(), &idx, format!("cannot read: {e}")))?;
        Ok(usize::try_from(len).unwrap_or(usize::MAX) / self.ld_entrysize())
    }

    fn ld_index(&self, entry: usize) -> Result<(u32, u32)> {
        let idx = self.path(".idx");
        let es = self.ld_entrysize();
        let b = self.read_range(&idx, (entry * es) as u64, es)?;
        if b.len() < es {
            return Err(Error::data(
                self.id(),
                &idx,
                format!("entry {entry} is outside the index"),
            ));
        }
        let off = le32(&b, 0);
        let size = match self.kind {
            Kind::RawLd { datasize: 2 } => le16(&b, 4),
            _ => le32(&b, 4),
        };
        Ok((off, size))
    }

    /// The raw `.dat` record of an index position: `key \n rest`.
    fn ld_raw_record(&self, entry: usize) -> Result<Vec<u8>> {
        let (off, size) = self.ld_index(entry)?;
        let dat = self.path(".dat");
        let data = self.read_range(&dat, u64::from(off), size as usize)?;
        if data.len() < size as usize {
            return Err(Error::data(
                self.id(),
                &dat,
                "file is shorter than its index expects",
            ));
        }
        Ok(data)
    }

    fn ld_key_of(&self, record: &[u8]) -> String {
        match record.iter().position(|&b| b == 10) {
            None => String::new(),
            Some(end) => {
                let k = decode(record.get(..end).unwrap_or(record), self.charset);
                let k = java_trim(&k).to_string();
                k.strip_suffix('\\').map(str::to_string).unwrap_or(k)
            }
        }
    }

    /// Keys in index order (the dictionary's own order).
    pub fn keys(&self) -> Result<Vec<String>> {
        let n = self.cardinality()?;
        (0..n)
            .map(|i| Ok(self.ld_key_of(&self.ld_raw_record(i)?)))
            .collect()
    }

    fn is_devotion(&self) -> bool {
        self.conf.get("Category") == Some("Daily Devotional")
    }

    fn has_feature(&self, name: &str) -> bool {
        if self.conf.get_all("Feature").iter().any(|f| f == name) {
            return true;
        }
        let st = self.conf.get("SourceType").unwrap_or("Plaintext");
        self.conf
            .get_all("GlobalOptionFilter")
            .iter()
            .any(|g| *g == format!("{st}{name}"))
    }

    fn normalize_for_search(&self, key: &str) -> String {
        if self.is_devotion() {
            key.to_string()
        } else {
            key.to_uppercase()
        }
    }

    /// `JSword`'s `external2internal`: the key as the index spells it.
    fn external2internal(&self, external: &str, pattern: &str) -> String {
        if self.is_devotion() {
            // JSword parses a date here. Keys of the form MM.DD are used as given.
            return external.to_string();
        }
        let greek = self.has_feature("GreekDef");
        let hebrew = self.has_feature("HebrewDef");
        if greek || hebrew {
            let Some((ty, number, _)) = strongs_split(external) else {
                return external.to_uppercase();
            };
            let last = external.chars().next_back().unwrap_or(ty);
            let trailing = last.is_alphabetic();
            let naslex = self.conf.initials.eq_ignore_ascii_case("naslex");
            let mut buf = String::new();
            if greek && hebrew {
                buf.push(ty.to_ascii_uppercase());
                buf.extend([format!("{number:04}")]);
                if trailing && naslex {
                    buf.extend(last.to_uppercase());
                }
                return buf;
            }
            if let Some((_, _, plen)) = strongs_split(pattern) {
                buf.push(ty.to_ascii_uppercase());
                if plen == 4 {
                    buf.extend([format!("{number:04}")]);
                } else {
                    buf.extend([format!("{number:05}")]);
                }
                if trailing && naslex {
                    buf.extend(last.to_uppercase());
                }
                return buf;
            }
            return format!("{number:05}");
        }
        external.to_uppercase()
    }

    /// `JSword`'s binary search. Returns the index, or a negative number when not found.
    fn ld_search(&self, key: &str) -> Result<i64> {
        let total = i64::try_from(self.cardinality()?).unwrap_or(i64::MAX);
        if total == 0 {
            return Ok(-1);
        }
        let (mut low, mut high) = (0i64, total);
        let mut found = -1i64;
        while high - low > 1 {
            let mid = (low + high) >> 1;
            let entry_key =
                self.ld_key_of(&self.ld_raw_record(usize::try_from(mid).unwrap_or_default())?);
            let wanted = self.normalize_for_search(&self.external2internal(key, &entry_key));
            match java_cmp(&entry_key, &wanted) {
                std::cmp::Ordering::Less => low = mid,
                std::cmp::Ordering::Greater => high = mid,
                std::cmp::Ordering::Equal => {
                    found = mid;
                    break;
                }
            }
        }
        if found >= 0 {
            return Ok(found);
        }
        let first = self.ld_key_of(&self.ld_raw_record(0)?);
        if java_cmp(&self.normalize_for_search(&first), key).is_eq() {
            return Ok(0);
        }
        Ok(-(high + 1))
    }

    /// Text of a dictionary entry, decoded and trimmed as `JSword` does. Link entries are followed.
    pub fn read_entry(&self, key: &str) -> Result<String> {
        self.require_ld()?;
        self.read_entry_inner(key, 0)
    }

    /// A dictionary entry as a document tree, chosen by the module's `SourceType`: TEI (and OSIS)
    /// markup is parsed, a module with no source type, `Plain` or `Plaintext` is plain text, one text node per
    /// line with a line break between lines. Other source types give [`Error::Unsupported`].
    pub fn read_entry_doc(&self, key: &str) -> Result<crate::osis::Document> {
        let source = self.conf.get("SourceType").unwrap_or("").trim();
        let tei = source.eq_ignore_ascii_case("TEI") || source.eq_ignore_ascii_case("OSIS");
        if !tei && !is_plain_text(source) {
            return Err(Error::Unsupported {
                module: self.id().to_string(),
                what: format!("source type {source}: only TEI and plain text entries are parsed"),
            });
        }
        let text = self.read_entry(key)?;
        Ok(if tei {
            crate::osis::parse(&text)
        } else {
            crate::osis::plain_text_document(&text)
        })
    }

    fn read_entry_inner(&self, key: &str, depth: u32) -> Result<String> {
        let not_found = || Error::KeyNotFound {
            module: self.id().to_string(),
            key: key.to_string(),
        };
        if depth > 32 {
            return Err(Error::data(
                self.id(),
                self.path(".dat"),
                format!("link loop at {key}"),
            ));
        }
        let pos = self.ld_search(key)?;
        if pos < 0 {
            return Err(not_found());
        }
        let raw = self.ld_raw_record(usize::try_from(pos).unwrap_or_default())?;
        let data = match self.kind {
            Kind::ZLd => self.zld_entry(&raw)?,
            _ => raw,
        };
        let key_end = data.iter().position(|&b| b == 10);
        if let Some(ke) = key_end {
            // link entry: "key \n @LINK target"
            let after_key = data.get(ke + 1..).unwrap_or_default();
            if let Some(link) = after_key.strip_prefix(b"@LINK").filter(|l| !l.is_empty()) {
                // The target runs to the next line break, which is kept and trimmed off below.
                let link_end = after_key
                    .iter()
                    .position(|&b| b == 10)
                    .map_or(link.len(), |p| (p + 1).saturating_sub(b"@LINK".len()));
                let target = decode(
                    link.get(..link_end.max(1).min(link.len())).unwrap_or(link),
                    self.charset,
                );
                return self.read_entry_inner(java_trim(&target), depth + 1);
            }
        }
        let text_start = key_end.map_or(0, |k| k + 1);
        // JSword: keyEnd == -1 gives textStart 0
        let text = data.get(text_start..).unwrap_or_default();
        Ok(java_trim(&decode(text, self.charset)).to_string())
    }

    /// For zLD: follow the block reference in the `.dat` record to the compressed block.
    fn zld_entry(&self, raw: &[u8]) -> Result<Vec<u8>> {
        let Some(ke) = raw.iter().position(|&b| b == 10) else {
            return Ok(Vec::new());
        };
        if ke + 9 > raw.len() {
            return Ok(Vec::new());
        }
        let block_num = u64::from(le32(raw, ke + 1));
        let block_entry = le32(raw, ke + 5) as usize;
        let (zdx, zdt) = (self.path(".zdx"), self.path(".zdt"));
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        if !matches!(&*cache, Some(c) if c.block == block_num) {
            let t = self.read_range(&zdx, block_num * 8, 8)?;
            if t.len() < 8 {
                return Ok(Vec::new());
            }
            let (start, size) = (u64::from(le32(&t, 0)), le32(&t, 4) as usize);
            let data = self.read_range(&zdt, start, size)?;
            if data.len() < size {
                return Err(Error::data(
                    self.id(),
                    &zdt,
                    "file is shorter than its index expects",
                ));
            }
            let comp = self.compression.ok_or_else(|| Error::Unsupported {
                module: self.id().to_string(),
                what: format!("unknown CompressType {:?}", self.conf.get("CompressType")),
            })?;
            let unc = comp
                .uncompress(&data, None)
                .map_err(|m| Error::data(self.id(), &zdt, m))?;
            *cache = Some(CachedBlock {
                testament: None,
                block: block_num,
                data: unc,
            });
        }
        let unc = cache.as_ref().map_or(&[][..], |c| &c.data);
        if unc.len() < 4 {
            return Ok(Vec::new());
        }
        let count = le32(unc, 0) as usize;
        if block_entry >= count {
            return Ok(Vec::new());
        }
        let eo = 4 + 8 * block_entry;
        if eo + 8 > unc.len() {
            return Err(Error::data(
                self.id(),
                &zdt,
                "block entry table is truncated",
            ));
        }
        let (start, mut size) = (le32(unc, eo) as usize, le32(unc, eo + 4) as usize);
        let Some(from_start) = unc.get(start..) else {
            return Err(Error::data(
                self.id(),
                &zdt,
                "entry starts outside its block",
            ));
        };
        if let Some(nul) = from_start.iter().position(|&b| b == 0) {
            if nul + 1 == size {
                size -= 1;
            }
        }
        let Some(entry) = from_start.get(..size) else {
            return Err(Error::data(self.id(), &zdt, "entry ends outside its block"));
        };
        Ok(entry.to_vec())
    }
}

fn block_char(conf: &Conf) -> char {
    match conf.get("BlockType").unwrap_or("CHAPTER") {
        "BOOK" => 'b',
        "VERSE" => 'v',
        _ => 'c',
    }
}

/// `^([GH])(\d+)((!)?([a-z])?)$`, returning (type letter, number, digit count).
fn strongs_split(s: &str) -> Option<(char, u64, usize)> {
    let mut chars = s.chars();
    let ty = chars.next()?;
    if ty != 'G' && ty != 'H' {
        return None;
    }
    let rest = chars.as_str();
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let (number, tail) = rest.split_at_checked(digits)?;
    let ok = matches!(
        tail.as_bytes(),
        [] | [b'a'..=b'z' | b'!'] | [b'!', b'a'..=b'z']
    );
    if !ok {
        return None;
    }
    let number: u64 = number.parse().ok()?;
    Some((ty, number, digits))
}
