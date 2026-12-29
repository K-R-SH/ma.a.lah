//! Mapping verses between versification systems.
//!
//! A port of `JSword`'s `VersificationsMapper`, `VersificationToKJVMapper`, `QualifiedKey` and
//! `FileVersificationMapping`. Every system has a table (`data/mapping/<System>.properties`,
//! copied from `JSword`) that says how its verses line up with the verses of **`KJVAPlus`**, a system
//! that holds the verses of all the others. Mapping from system A to system B goes A → `KJVAPlus` →
//! B. A verse can map to one verse, to several, to part of a verse (`Num.26.1!a`, the first part)
//! or to none. When a table says nothing about a verse, it maps to the same book, chapter and
//! verse if the target system has it, and to nothing if it does not.
//!
//! The tables are read exactly as `JSword` reads them, quirks included:
//!
//! - an entry that cannot be read is skipped (`JSword` logs it), and an entry that fails half way
//!   keeps what it had already added;
//! - a verse is identified by its ordinal and its sub-verse part, so a mapping looked up for
//!   `Num.26.1` does not find one stored for `Num.26.1!a`;
//! - a verse whose bare range starts on a sub-verse and has no table entry of its own makes
//!   `JSword` throw a `ClassCastException`. That happens for Synodal `1Kgs.18.34`, and
//!   [`map_verse`] gives [`Error::Mapping`] there, so that no wrong result is made up.
//!
//! Offset entries (`+1`, `-2`) are not used by any bundled table, so they are not read: an entry
//! with an offset is skipped, as an unreadable one is.

use crate::books;
use crate::error::{Error, Result};
use crate::passage::Passage;
use crate::reference::VerseKey;
use crate::versification::Versification;
use std::collections::HashMap;
use std::sync::OnceLock;

macro_rules! tables {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../data/mapping/", $name, ".properties")))),*]
    };
}

/// `(system name, table text)`. `KJVAPlus` has no table: it is the hub.
const TABLES: &[(&str, &str)] = tables![
    "Calvin",
    "Catholic",
    "Catholic2",
    "DarbyFr",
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
    "Segond",
    "Synodal",
    "SynodalProt",
    "Vulg",
];

/// A book, chapter and verse as written, which can differ from what the ordinal stands for.
type Pos = (&'static str, u32, u32);

/// A verse in a system: its ordinal, and the part of the verse (`a`, `b`) if only a part.
///
/// `JSword` does not check a verse when it makes one. A verse past the end of its chapter shares an
/// ordinal with the next chapter's first verses, and one in a book or chapter the system lacks has
/// ordinal 0. Two verses are the same when ordinal and part are the same, but the book, chapter and
/// verse as written (`pos`) are what is checked when the verse is moved to another system, so they
/// are kept. `ghost` marks a verse with no place in its system (ordinal 0): it can be moved on
/// but never ends up in a result.
#[derive(Clone, Debug)]
struct V {
    ord: u32,
    sub: Option<String>,
    pos: Option<Pos>,
    ghost: bool,
}

impl PartialEq for V {
    fn eq(&self, o: &V) -> bool {
        self.ord == o.ord && self.sub == o.sub
    }
}
impl Eq for V {}
impl std::hash::Hash for V {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.ord.hash(h);
        self.sub.hash(h);
    }
}

impl V {
    fn whole(ord: u32) -> V {
        V {
            ord,
            sub: None,
            pos: None,
            ghost: false,
        }
    }
    fn is_whole(&self) -> bool {
        self.sub.as_deref().is_none_or(str::is_empty)
    }
    fn pos_in(&self, v11n: &'static Versification) -> Pos {
        self.pos.unwrap_or_else(|| {
            let (b, c, vs) = v11n.decode_ordinal(self.ord);
            (books::static_osis(b), c, vs)
        })
    }
}

/// One verse or a range of more than one, with any sub-verse parts at its ends.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Q {
    One(V),
    Range(V, V),
}

/// A key without sub-verse parts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Whole {
    One(u32),
    Range(u32, u32),
}

impl Whole {
    fn cardinality(self) -> u32 {
        match self {
            Whole::One(_) => 1,
            Whole::Range(s, e) => e - s + 1,
        }
    }
    fn span(self) -> (u32, u32) {
        match self {
            Whole::One(o) => (o, o),
            Whole::Range(s, e) => (s, e),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Absent {
    Default,
    /// The table's own system has no verse here (`?` on the left).
    InLeft,
    /// `KJVAPlus` has no verse here (`?Section` on the right).
    InKjv,
}

/// `JSword`'s `QualifiedKey`: a key, or the lack of one with the reason.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Qk {
    absent: Absent,
    section: Option<String>,
    q: Option<Q>,
}

/// `new VerseRange(start, end)`: swaps a reversed pair; a pair of the same verse keeps the start.
fn range_of(start: V, end: V) -> Q {
    match end.ord.cmp(&start.ord) {
        std::cmp::Ordering::Less => Q::Range(end, start),
        std::cmp::Ordering::Equal => Q::One(start),
        std::cmp::Ordering::Greater => Q::Range(start, end),
    }
}

impl Qk {
    fn of(q: Q) -> Qk {
        Qk {
            absent: Absent::Default,
            section: None,
            q: Some(q),
        }
    }
    fn one(ord: u32) -> Qk {
        Qk::of(Q::One(V::whole(ord)))
    }
    /// The key without sub-verse parts. A ghost has none: it never reaches a result.
    fn whole_key(&self) -> Option<Whole> {
        match self.q.as_ref()? {
            Q::One(v) if !v.ghost => Some(Whole::One(v.ord)),
            Q::Range(s, e) if !s.ghost && !e.ghost => Some(Whole::Range(s.ord, e.ord)),
            _ => None,
        }
    }
    fn from_whole(w: Whole) -> Qk {
        match w {
            Whole::One(o) => Qk::one(o),
            Whole::Range(s, e) => Qk::of(Q::Range(V::whole(s), V::whole(e))),
        }
    }
    fn is_whole(&self) -> bool {
        match &self.q {
            None => true,
            Some(Q::One(v)) => v.is_whole(),
            Some(Q::Range(s, e)) => s.is_whole() && e.is_whole(),
        }
    }
    /// The whole key as a single verse. `JSword` casts, and fails for a range.
    fn verse(&self) -> Result<u32> {
        match self.whole_key() {
            Some(Whole::One(o)) => Ok(o),
            _ => Err(Error::Mapping("a range where JSword expects one verse (ClassCastException in QualifiedKey.getVerse)".into())),
        }
    }
    fn osis_id(&self, v11n: &'static Versification) -> String {
        let id = |v: &V| {
            let (b, c, vs) = v.pos_in(v11n);
            match &v.sub {
                Some(s) if !s.is_empty() => format!("{b}.{c}.{vs}!{s}"),
                _ => format!("{b}.{c}.{vs}"),
            }
        };
        match &self.q {
            Some(Q::One(v)) => id(v),
            Some(Q::Range(s, e)) => format!("{}-{}", id(s), id(e)),
            None => String::new(),
        }
    }

    /// The same key in another system: the same book, chapter and verse, if it exists there.
    /// Sub-verse parts are dropped. `from` is the system the key is in.
    ///
    /// `JSword` accepts chapter 0, verse 0 of a book the system lacks, so a book introduction passes
    /// through a system without the book as a ghost and can come out in one that has it.
    fn reversify(&self, from: &'static Versification, to: &'static Versification) -> Qk {
        let Some(q) = &self.q else {
            return self.clone();
        };
        let conv = |v: &V| -> Option<V> {
            let (b, c, vs) = v.pos_in(from);
            let has_book = to.contains_book(b);
            if to.is_valid(b, c, vs) || (!has_book && c == 0 && vs == 0) {
                Some(V {
                    ord: to.ordinal(b, c, vs),
                    sub: None,
                    pos: Some((b, c, vs)),
                    ghost: !has_book,
                })
            } else {
                None
            }
        };
        let done = match q {
            Q::One(v) => conv(v).map(Q::One),
            Q::Range(s, e) => match (conv(s), conv(e)) {
                (Some(s), Some(e)) => Some(range_of(s, e)),
                _ => None,
            },
        };
        match done {
            Some(q) => Qk::of(q),
            None if to.name == "KJV" => Qk {
                absent: Absent::InKjv,
                section: Some(self.osis_id(from)),
                q: None,
            },
            None => Qk {
                absent: Absent::InLeft,
                section: None,
                q: None,
            },
        }
    }
}

/// The ranges a mapped key covers, as ordinal pairs in the target system.
type Spans = Vec<(u32, u32)>;

/// The table of one system against `KJVAPlus`.
struct Mapper {
    nonkjv: &'static Versification,
    kjv: &'static Versification,
    to_kjv: HashMap<V, Vec<Qk>>,
    from_kjv: HashMap<Qk, Passage>,
    absent: Passage,
}

impl Mapper {
    fn new(nonkjv: &'static Versification, text: &str) -> Mapper {
        let kjv = kjv_a_plus();
        let mut m = Mapper {
            nonkjv,
            kjv,
            to_kjv: HashMap::new(),
            from_kjv: HashMap::new(),
            absent: Passage::empty(kjv),
        };
        for line in text.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (left, right) = match line.split_once('=') {
                Some((l, r)) => (l, Some(r)),
                None => (line, None),
            };
            // A failed entry is skipped, keeping whatever it added before it failed.
            m.process_entry(left, right);
        }
        m
    }

    fn process_entry(&mut self, left: &str, kjv: Option<&str>) -> Option<()> {
        if left.is_empty() || left == "!zerosUnmapped" {
            return Some(());
        }
        let left = self.get_range(self.nonkjv, Some(left), None)?;
        let kjv = self.get_range(self.kjv, kjv, left.whole_key())?;
        self.add_mappings(&left, &kjv)
    }

    fn get_range(
        &self,
        v11n: &'static Versification,
        text: Option<&str>,
        _basis: Option<Whole>,
    ) -> Option<Qk> {
        let text = text.filter(|t| !t.is_empty())?;
        match text.bytes().next()? {
            b'?' => {
                if v11n.name == self.nonkjv.name {
                    Some(Qk {
                        absent: Absent::InLeft,
                        section: None,
                        q: None,
                    })
                } else {
                    Some(Qk {
                        absent: Absent::InKjv,
                        section: Some(text.to_string()),
                        q: None,
                    })
                }
            }
            // offsets: no bundled table has one
            b'+' | b'-' => None,
            _ => parse_osis_ref(v11n, text).map(Qk::of),
        }
    }

    fn add_mappings(&mut self, left: &Qk, kjv: &Qk) -> Option<()> {
        if left.absent == Absent::InLeft {
            let (s, e) = kjv.whole_key()?.span();
            self.absent.add_range(s, e);
            return Some(());
        }
        let lw = left.whole_key()?;
        if lw.cardinality() == 1 {
            let lv = left.verse().ok()?;
            self.add_one_to_many(lv, kjv);
            Some(())
        } else {
            self.add_many_to_many(lw, kjv)
        }
    }

    fn add_many_to_many(&mut self, left: Whole, kjv: &Qk) -> Option<()> {
        let (ls, le) = left.span();
        let kw = kjv.whole_key();
        if let Some(kw) = kw.filter(|k| k.cardinality() != 1) {
            let (ks, ke) = kw.span();
            let (lc, kc) = (i64::from(left.cardinality()), i64::from(kw.cardinality()));
            let diff = (lc - kc).abs();
            if diff > 1 {
                return None; // cardinality error: nothing added yet
            }
            let skip0 = diff == 1;
            let mut l = ls;
            let mut k = ks;
            while l <= le {
                // the right side must have a verse for this left verse
                if k > ke {
                    return None;
                }
                let mut left_verse = l;
                l += 1;
                let mut right = k;
                k += 1;
                let mut kjv_key = Qk::one(right);
                if skip0 && self.nonkjv.decode_ordinal(left_verse).2 == 0 {
                    self.add_forward(left_verse, &kjv_key);
                    self.add_kjv_to(&kjv_key, left_verse);
                    if l > le {
                        return None;
                    }
                    left_verse = l;
                    l += 1;
                }
                if skip0 && self.kjv.decode_ordinal(right).2 == 0 {
                    self.add_forward(left_verse, &kjv_key);
                    self.add_kjv_to(&kjv_key, left_verse);
                    if k > ke {
                        return None;
                    }
                    right = k;
                    k += 1;
                    kjv_key = Qk::one(right);
                }
                self.add_forward(left_verse, &kjv_key);
                self.add_kjv_to(&kjv_key, left_verse);
            }
            if k <= ke {
                return None;
            }
        } else {
            for left_key in ls..=le {
                self.add_forward(left_key, kjv);
                self.add_kjv_to(kjv, left_key);
            }
        }
        Some(())
    }

    fn add_one_to_many(&mut self, left: u32, kjv: &Qk) {
        self.add_forward(left, kjv);
        match kjv.whole_key() {
            Some(w) if kjv.absent != Absent::InKjv && w.cardinality() != 1 => {
                let (s, e) = w.span();
                for o in s..=e {
                    self.add_kjv_to(&Qk::one(o), left);
                }
            }
            _ => self.add_kjv_to(kjv, left),
        }
    }

    fn add_forward(&mut self, left: u32, kjv: &Qk) {
        self.to_kjv
            .entry(V::whole(left))
            .or_default()
            .push(kjv.clone());
    }

    fn add_kjv_to(&mut self, kjv: &Qk, left: u32) {
        let nonkjv = self.nonkjv;
        self.from_kjv
            .entry(kjv.clone())
            .or_insert_with(|| Passage::empty(nonkjv))
            .add_range(left, left);
        if let Some(key) = kjv.whole_key().filter(|_| !kjv.is_whole()) {
            let whole = Qk::from_whole(key);
            self.from_kjv
                .entry(whole)
                .or_insert_with(|| Passage::empty(nonkjv))
                .add_range(left, left);
        }
    }

    /// The `KJVAPlus` keys for a verse of this system.
    fn map(&self, verse: u32) -> Vec<Qk> {
        match self.to_kjv.get(&V::whole(verse)) {
            Some(list) if !list.is_empty() => list.clone(),
            _ => vec![Qk::one(verse).reversify(self.nonkjv, self.kjv)],
        }
    }

    /// The keys of this system for a `KJVAPlus` key, or `None` when there is none to give.
    fn unmap(&self, kjv: &Qk) -> Result<Option<Spans>> {
        let mut left = self.from_kjv.get(kjv);
        if left.is_none() && !kjv.is_whole() {
            let o = kjv.verse()?;
            left = self.from_kjv.get(&Qk::one(o));
        }
        if let Some(p) = left {
            return Ok(Some(p.ranges().to_vec()));
        }
        if let Some(w) = kjv.whole_key() {
            let (s, e) = w.span();
            if (s..=e).all(|o| self.absent.contains_ordinal(o)) {
                return Ok(Some(Vec::new()));
            }
        }
        Ok(kjv
            .reversify(self.kjv, self.nonkjv)
            .whole_key()
            .map(|w| vec![w.span()]))
    }
}

/// `JSword`'s `OsisParser.parseOsisRef`: `Gen.1.1`, `Gen.1.1-Gen.1.5`, `Num.26.1!a`, `Gen.1` (from
/// verse 1 to the end of the chapter when it ends a range). `None` when it cannot be read.
fn parse_osis_ref(v11n: &'static Versification, text: &str) -> Option<Q> {
    let ids: Vec<&str> = text.split('-').collect();
    if ids.is_empty() || ids.len() > 2 || ids.iter().any(|s| s.is_empty()) {
        return None;
    }
    let first = ids.first()?;
    let mut start: Vec<String> = first.split('.').map(str::to_string).collect();
    if start.iter().any(std::string::String::is_empty) || start.len() > 3 {
        return None;
    }
    while start.len() < 3 {
        start.push("1".into());
    }
    let mut end: Vec<String> = ids
        .get(1)
        .unwrap_or(first)
        .split('.')
        .map(str::to_string)
        .collect();
    if end.iter().any(std::string::String::is_empty) {
        return None;
    }
    if end.len() < 3 {
        let book = books::from_osis(end.first()?)?;
        if !v11n.contains_book(book) {
            return None;
        }
        let chapter = if end.len() == 1 {
            let c = v11n.last_chapter(book);
            end.push(c.to_string());
            c
        } else {
            end.get(1)?.parse().ok()?
        };
        end.push(v11n.last_verse(book, chapter).to_string());
    }
    let s = parse_osis_id(v11n, &start)?;
    let e = parse_osis_id(v11n, &end)?;
    Some(range_of(s, e))
}

fn parse_osis_id(v11n: &'static Versification, parts: &[String]) -> Option<V> {
    let book = books::from_osis(parts.first()?)?;
    let mut it = parts.get(2)?.split('!');
    let verse: u32 = it.next()?.parse().ok()?;
    let sub = it.next().filter(|s| !s.is_empty()).map(str::to_string);
    let chapter: u32 = parts.get(1)?.parse().ok()?;
    let ghost = !v11n.contains_book(book) || chapter > v11n.last_chapter(book);
    Some(V {
        ord: v11n.ordinal(book, chapter, verse),
        sub,
        pos: Some((books::static_osis(book), chapter, verse)),
        ghost,
    })
}

#[expect(
    clippy::expect_used,
    reason = "a system of the data built into the crate"
)]
fn kjv_a_plus() -> &'static Versification {
    Versification::by_name("KJVAPlus").expect("KJVAPlus is a registered system")
}

#[expect(
    clippy::expect_used,
    reason = "the tables are built into the crate, one for each system in it"
)]
fn mappers() -> &'static HashMap<&'static str, Mapper> {
    static M: OnceLock<HashMap<&'static str, Mapper>> = OnceLock::new();
    M.get_or_init(|| {
        TABLES
            .iter()
            .map(|(name, text)| {
                (
                    *name,
                    Mapper::new(
                        Versification::by_name(name).expect("a table for each registered system"),
                        text,
                    ),
                )
            })
            .collect()
    })
}

/// Map one verse into another versification system. The result is a passage in the target system:
/// empty when the verse has no counterpart there, and more than one verse when the target splits
/// or merges verses. Mapping into the verse's own system gives that verse.
pub fn map_verse(key: &VerseKey, target: &'static Versification) -> Result<Passage> {
    let src = key.versification();
    let mut out = Passage::empty(target);
    if src.name == target.name {
        out.add(key)?;
        return Ok(out);
    }
    let kjv = kjv_a_plus();
    let ord = key.ordinal();
    let kjv_keys: Vec<Qk> = match mappers().get(src.name.as_str()) {
        None => {
            // KJVAPlus itself, or a system with no table
            let q = Qk::one(ord).reversify(src, kjv);
            if q.q.is_some() {
                vec![q]
            } else {
                Vec::new()
            }
        }
        Some(m) => m.map(ord),
    };
    if target.name == kjv.name {
        for k in &kjv_keys {
            if let Some(w) = k.whole_key() {
                let (s, e) = w.span();
                out.add_range(s, e);
            }
        }
        return Ok(out);
    }
    let Some(tm) = mappers().get(target.name.as_str()) else {
        // No table for the target: take the same book, chapter and verse where it exists.
        for k in &kjv_keys {
            if k.q.is_some() {
                if let Some(w) = k.reversify(kjv, target).whole_key() {
                    let (s, e) = w.span();
                    out.add_range(s, e);
                }
            }
        }
        return Ok(out);
    };
    for k in &kjv_keys {
        if let Some(spans) = tm.unmap(k)? {
            for (s, e) in spans {
                out.add_range(s, e);
            }
        }
    }
    Ok(out)
}

/// Map every verse of a passage into another system and join the results.
pub fn map_passage(passage: &Passage, target: &'static Versification) -> Result<Passage> {
    if passage.versification().name == target.name {
        return Ok(passage.clone());
    }
    let mut out = Passage::empty(target);
    for v in passage.verses() {
        let m = map_verse(&v, target)?;
        for &(s, e) in m.ranges() {
            out.add_range(s, e);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(name: &str) -> &'static Versification {
        Versification::by_name(name).unwrap()
    }

    fn map(src: &str, text: &str, target: &str) -> String {
        let k = VerseKey::parse(v(src), text).unwrap();
        map_verse(&k, v(target)).unwrap().osis_ref()
    }

    #[test]
    fn hebrew_psalm_title_verse_moves_to_kjv_verse_0() {
        // MT counts the title as verse 1; the KJV makes it the heading (verse 0).
        assert_eq!(map("MT", "Ps 3:1", "KJV"), "Ps.3.0");
        assert_eq!(map("MT", "Ps 3:2", "KJV"), "Ps.3.1");
        assert_eq!(map("KJV", "Ps 3:1", "MT"), "Ps.3.2");
    }

    #[test]
    fn verse_that_is_the_same_in_both_maps_to_itself() {
        assert_eq!(map("MT", "Gen 1:1", "KJV"), "Gen.1.1");
        assert_eq!(map("KJV", "John 3:16", "Vulg"), "John.3.16");
    }

    #[test]
    fn one_verse_becomes_the_start_of_another() {
        // MT Gen 32:1 is KJV Gen 31:55
        assert_eq!(map("MT", "Gen 32:1", "KJV"), "Gen.31.55");
    }

    #[test]
    fn a_verse_with_no_counterpart_gives_an_empty_result() {
        // Catholic books are not in the KJV
        let k = VerseKey::parse(v("Catholic"), "Tob 1:1").unwrap();
        assert!(map_verse(&k, v("KJV")).unwrap().is_empty());
        // and the way back
        let k = VerseKey::parse(v("KJV"), "Gen 1:1").unwrap();
        assert!(!map_verse(&k, v("Catholic")).unwrap().is_empty());
    }

    #[test]
    fn mapping_into_the_same_system_is_the_verse() {
        assert_eq!(map("KJV", "Gen 1:1", "KJV"), "Gen.1.1");
    }

    #[test]
    fn passage_maps_verse_by_verse() {
        let p = Passage::parse(v("MT"), "Ps 3:1-3").unwrap();
        let m = map_passage(&p, v("KJV")).unwrap();
        assert_eq!(m.osis_ref(), "Ps.3.0-Ps.3.2");
    }

    #[test]
    fn jsword_fails_on_the_one_entry_that_starts_on_a_part_of_a_verse() {
        let k = VerseKey::parse(v("Synodal"), "1Kgs 18:34").unwrap();
        assert!(matches!(map_verse(&k, v("KJV")), Err(Error::Mapping(_))));
        // into KJVAPlus it works
        assert!(!map_verse(&k, v("KJVAPlus")).unwrap().is_empty());
    }
}
