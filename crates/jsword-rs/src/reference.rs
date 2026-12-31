//! Parsing and printing of references such as `John 3:16-18; Rom 1`.
//!
//! A port of `JSword`'s `AccuracyType`, `VerseFactory`, `VerseRangeFactory` and the naming code of
//! `Verse`, `VerseRange` and `AbstractPassage`. English book names only.
//!
//! Known differences from `JSword`: sub-verse identifiers (`Gen 1:1!a`) are accepted and ignored, and
//! digits outside ASCII are not understood.

use crate::books::{find_book, is_short_book, preferred_name};
use crate::error::{Error, Result};
use crate::versification::Versification;
use std::cmp::Ordering;

fn err<T>(msg: impl Into<String>) -> Result<T> {
    Err(Error::NoSuchKey(msg.into()))
}

/// A book, chapter and verse. Not checked against a versification until it is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pos {
    pub book: &'static str,
    pub chapter: u32,
    pub verse: u32,
}

/// A single verse key, always tied to one versification.
#[derive(Debug, Clone, Copy)]
pub struct VerseKey {
    v11n: &'static Versification,
    ordinal: u32,
}

impl PartialEq for VerseKey {
    fn eq(&self, other: &Self) -> bool {
        self.v11n.name == other.v11n.name && self.ordinal == other.ordinal
    }
}
impl Eq for VerseKey {}

impl VerseKey {
    #[must_use]
    pub fn from_ordinal(v11n: &'static Versification, ordinal: u32) -> VerseKey {
        VerseKey {
            v11n,
            ordinal: ordinal.min(v11n.max_ordinal()),
        }
    }

    /// A key from book, chapter and verse. Errors when the verse does not exist in the system.
    pub fn new(
        v11n: &'static Versification,
        book: &str,
        chapter: u32,
        verse: u32,
    ) -> Result<VerseKey> {
        validate(v11n, Some(book), chapter, verse)?;
        Ok(VerseKey {
            v11n,
            ordinal: v11n.ordinal(book, chapter, verse),
        })
    }

    /// Parse one verse (`Jn 3:16`). A book alone gives its introduction, a chapter alone its heading.
    pub fn parse(v11n: &'static Versification, text: &str) -> Result<VerseKey> {
        if text.is_empty() {
            return err("empty reference");
        }
        let parts = tokenize(text)?;
        let acc = Accuracy::from_text(v11n, text, &parts, None, None)?;
        let p = acc.create_start(v11n, None, &parts)?;
        validate(v11n, Some(p.book), p.chapter, p.verse)?;
        Ok(VerseKey {
            v11n,
            ordinal: v11n.ordinal(p.book, p.chapter, p.verse),
        })
    }

    #[must_use]
    pub fn versification(&self) -> &'static Versification {
        self.v11n
    }
    #[must_use]
    pub fn ordinal(&self) -> u32 {
        self.ordinal
    }
    #[must_use]
    pub fn pos(&self) -> Pos {
        pos_of(self.v11n, self.ordinal)
    }
    #[must_use]
    pub fn book(&self) -> &'static str {
        self.pos().book
    }
    #[must_use]
    pub fn chapter(&self) -> u32 {
        self.pos().chapter
    }
    #[must_use]
    pub fn verse(&self) -> u32 {
        self.pos().verse
    }

    /// `Gen.1.1`
    #[must_use]
    pub fn osis_id(&self) -> String {
        let p = self.pos();
        format!("{}.{}.{}", p.book, p.chapter, p.verse)
    }

    /// `Genesis 1:1`
    #[must_use]
    pub fn name(&self) -> String {
        verse_name(self.pos(), None)
    }

    /// Order two keys. Keys of different versifications cannot be compared.
    pub fn try_cmp(&self, other: &VerseKey) -> Result<Ordering> {
        if self.v11n.name != other.v11n.name {
            return err(format!(
                "cannot compare keys of {} and {}; map one first",
                self.v11n.name, other.v11n.name
            ));
        }
        Ok(self.ordinal.cmp(&other.ordinal))
    }
}

impl std::fmt::Display for VerseKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

// ---------------------------------------------------------------- validation and naming

pub(crate) fn validate(
    v11n: &Versification,
    book: Option<&str>,
    chapter: u32,
    verse: u32,
) -> Result<()> {
    let Some(book) = book else {
        return err("Book must not be null");
    };
    let max_chapter = v11n.last_chapter(book);
    if chapter > max_chapter {
        return err(format!(
            "Chapter should be between 0 and {max_chapter} for {} (given {chapter}).",
            preferred_name(book)
        ));
    }
    let max_verse = v11n.last_verse(book, chapter);
    if verse > max_verse {
        return err(format!(
            "Verse should be between 0 and {max_verse} for {} {chapter} (given {verse}).",
            preferred_name(book)
        ));
    }
    Ok(())
}

/// `Verse.doGetName`: the name of a verse, shortened relative to the verse before it.
pub(crate) fn verse_name(p: Pos, base: Option<Pos>) -> String {
    if is_short_book(p.book) {
        return match base {
            Some(b) if b.book == p.book => p.verse.to_string(),
            _ => format!("{} {}", preferred_name(p.book), p.verse),
        };
    }
    match base {
        Some(b) if b.book == p.book => {
            if b.chapter == p.chapter {
                p.verse.to_string()
            } else {
                format!("{}:{}", p.chapter, p.verse)
            }
        }
        _ => format!("{} {}:{}", preferred_name(p.book), p.chapter, p.verse),
    }
}

fn is_start_of_chapter(p: Pos) -> bool {
    p.verse <= 1
}
fn is_end_of_chapter(v: &Versification, p: Pos) -> bool {
    p.verse == v.last_verse(p.book, p.chapter)
}
/// `Gen.1`: the OSIS id of the chapter of `p`.
fn chapter_id(p: Pos) -> String {
    format!("{}.{}", p.book, p.chapter)
}

fn is_start_of_book(p: Pos) -> bool {
    p.verse <= 1 && p.chapter <= 1
}
fn is_end_of_book(v: &Versification, p: Pos) -> bool {
    p.verse == v.last_verse(p.book, p.chapter) && p.chapter == v.last_chapter(p.book)
}

pub(crate) fn pos_of(v: &Versification, ordinal: u32) -> Pos {
    let (b, c, vs) = v.decode_ordinal(ordinal);
    Pos {
        book: crate::books::static_osis(b),
        chapter: c,
        verse: vs,
    }
}

/// `VerseRange.getName(base)`
pub(crate) fn range_name(v: &Versification, start: Pos, end: Pos, base: Option<Pos>) -> String {
    let whole_books = is_start_of_book(start) && is_end_of_book(v, end);
    let whole_chapters = is_start_of_chapter(start) && is_end_of_chapter(v, end);
    if start.book != end.book {
        if whole_books {
            return format!(
                "{}-{}",
                preferred_name(start.book),
                preferred_name(end.book)
            );
        }
        if whole_chapters {
            return format!(
                "{} {}-{} {}",
                preferred_name(start.book),
                start.chapter,
                preferred_name(end.book),
                end.chapter
            );
        }
        if start.chapter != 0 && start.verse == 0 {
            return format!(
                "{} {}-{}",
                preferred_name(start.book),
                start.chapter,
                verse_name(end, base)
            );
        }
        if start.chapter == 0 && start.verse == 0 {
            return format!("{}-{}", preferred_name(start.book), verse_name(end, base));
        }
        return format!("{}-{}", verse_name(start, base), verse_name(end, base));
    }
    if whole_books {
        return preferred_name(start.book).to_string();
    }
    if start.chapter != end.chapter {
        if whole_chapters {
            return format!(
                "{} {}-{}",
                preferred_name(start.book),
                start.chapter,
                end.chapter
            );
        }
        return format!("{}-{}:{}", verse_name(start, base), end.chapter, end.verse);
    }
    if whole_chapters {
        return format!("{} {}", preferred_name(start.book), start.chapter);
    }
    if start.verse != end.verse {
        return format!("{}-{}", verse_name(start, base), end.verse);
    }
    verse_name(start, base)
}

fn osis_pos(p: Pos) -> String {
    format!("{}.{}.{}", p.book, p.chapter, p.verse)
}

/// `VerseRange.getOsisRef`
pub(crate) fn range_osis_ref(v: &Versification, start: Pos, end: Pos) -> String {
    if start.book != end.book {
        let mut s = String::new();
        if is_start_of_book(start) {
            s.push_str(start.book);
        } else if is_start_of_chapter(start) {
            s.push_str(&chapter_id(start));
        } else {
            s.push_str(&osis_pos(start));
        }
        s.push('-');
        if is_end_of_book(v, end) {
            s.push_str(end.book);
        } else if is_end_of_chapter(v, end) {
            s.push_str(&chapter_id(end));
        } else {
            s.push_str(&osis_pos(end));
        }
        return s;
    }
    if is_start_of_book(start) && is_end_of_book(v, end) {
        return start.book.to_string();
    }
    if start.chapter != end.chapter {
        let mut s = String::new();
        if is_start_of_chapter(start) {
            s.push_str(&chapter_id(start));
        } else {
            s.push_str(&osis_pos(start));
        }
        s.push('-');
        if is_end_of_chapter(v, end) {
            s.push_str(&chapter_id(end));
        } else {
            s.push_str(&osis_pos(end));
        }
        return s;
    }
    if is_start_of_chapter(start) && is_end_of_chapter(v, end) {
        return format!("{}.{}", start.book, start.chapter);
    }
    if start.verse != end.verse {
        return format!("{}-{}", osis_pos(start), osis_pos(end));
    }
    osis_pos(start)
}

// ---------------------------------------------------------------- parsing

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn is_end_marker(t: &str) -> bool {
    t == "$" || t == "ff"
}

/// `AccuracyType.tokenize`: split `John 3:16` into `["John", "3", "16"]`.
pub fn tokenize(input: &str) -> Result<Vec<String>> {
    let chars: Vec<char> = input.chars().collect();
    let mut normalized: Vec<char> = Vec::new();
    let mut args: Vec<String> = Vec::new();
    let mut last = '0';
    let mut found_sub = false;
    let too_many = || -> Result<Vec<String>> {
        err(format!(
            "Too many parts to the Verse. (Parts are separated by any of {input})"
        ))
    };
    for (i, &cur) in chars.iter().enumerate() {
        if cur == '!' {
            found_sub = true;
            if args.len() >= 8 {
                return too_many();
            }
            args.push(normalized.iter().collect());
            normalized.clear();
        }
        if found_sub {
            normalized.push(cur);
            continue;
        }
        let next = chars.get(i + 1).copied().unwrap_or(' ');
        let char_is_digit =
            cur == '$' || is_digit(cur) || (cur == 'f' && next == 'f' && !last.is_alphabetic());
        if char_is_digit || cur.is_alphabetic() {
            let mut boundary = true;
            // Java looks two back only from the fourth character on.
            let before2 = i
                .checked_sub(2)
                .filter(|_| i > 2)
                .and_then(|at| chars.get(at))
                .copied()
                .unwrap_or('0');
            let was_digit = last == '$' || is_digit(last) || (last == 'f' && before2 == 'f');
            if was_digit || last.is_alphabetic() {
                boundary = false;
                if !normalized.is_empty() && was_digit != char_is_digit {
                    boundary = true;
                }
            }
            if boundary {
                if char_is_digit {
                    if args.len() >= 8 {
                        return too_many();
                    }
                    args.push(normalized.iter().collect());
                    normalized.clear();
                } else {
                    normalized.push(' ');
                }
            }
            normalized.push(cur);
        }
        if !normalized.is_empty() {
            last = cur;
        }
    }
    if args.len() >= 8 {
        return too_many();
    }
    args.push(normalized.iter().collect());
    Ok(args)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Accuracy {
    BookVerse,
    BookChapter,
    BookOnly,
    ChapterVerse,
    ChapterOnly,
    VerseOnly,
}

/// What the previous range of a list was, used to read `; 5` or `, 3` as chapter or verse.
#[derive(Debug, Clone, Copy)]
struct Basis {
    end: Pos,
    whole_chapter: bool,
}

fn parse_int(text: &str) -> Result<u32> {
    text.parse::<i32>()
        .ok()
        .and_then(|n| u32::try_from(n).ok())
        .map_or_else(
            || err(format!("Cannot understand {text} as a chapter or verse.")),
            Ok,
        )
}

fn check_valid_number(text: &str) -> Result<()> {
    if is_end_marker(text) {
        Ok(())
    } else {
        parse_int(text).map(|_| ())
    }
}

fn sub_identifier(parts: &[String]) -> Option<&str> {
    parts.last().and_then(|p| p.strip_prefix('!'))
}

fn get_chapter(v: &Versification, book: &str, s: &str) -> Result<u32> {
    if is_end_marker(s) {
        Ok(v.last_chapter(book))
    } else {
        parse_int(s)
    }
}

fn get_verse(v: &Versification, book: &str, chapter: u32, s: &str) -> Result<u32> {
    if is_end_marker(s) {
        Ok(v.last_verse(book, chapter))
    } else {
        parse_int(s)
    }
}

/// The part at `i`. A missing one reads as empty, which no number or book name accepts.
fn part(parts: &[String], i: usize) -> &str {
    parts.get(i).map_or("", String::as_str)
}

fn book_of(v: &Versification, text: &str) -> Option<&'static str> {
    find_book(text).filter(|b| v.contains_book(b))
}

impl Accuracy {
    fn is_verse(self) -> bool {
        matches!(
            self,
            Accuracy::BookVerse | Accuracy::ChapterVerse | Accuracy::VerseOnly
        )
    }
    fn is_chapter(self) -> bool {
        matches!(self, Accuracy::BookChapter | Accuracy::ChapterOnly)
    }

    fn from_text(
        v: &Versification,
        original: &str,
        parts: &[String],
        verse_acc: Option<Accuracy>,
        basis: Option<&Basis>,
    ) -> Result<Accuracy> {
        let mut n = parts.len();
        if parts.last().is_some_and(|p| p.starts_with('!')) {
            n -= 1;
        }
        let too_many = || -> Result<Accuracy> {
            err(format!(
                "Too many parts to the Verse. (Parts are separated by any of {original}, {})",
                parts.join(", ")
            ))
        };
        match n {
            1 => {
                if book_of(v, part(parts, 0)).is_some() {
                    return Ok(Accuracy::BookOnly);
                }
                check_valid_number(part(parts, 0))?;
                if let Some(a) = verse_acc {
                    if a.is_verse() {
                        return Ok(Accuracy::VerseOnly);
                    }
                    if a.is_chapter() {
                        return Ok(Accuracy::ChapterOnly);
                    }
                }
                if let Some(b) = basis {
                    return Ok(if b.whole_chapter {
                        Accuracy::ChapterOnly
                    } else {
                        Accuracy::VerseOnly
                    });
                }
                too_many()
            }
            2 => match book_of(v, part(parts, 0)) {
                None => {
                    check_valid_number(part(parts, 0))?;
                    check_valid_number(part(parts, 1))?;
                    Ok(Accuracy::ChapterVerse)
                }
                Some(b) => Ok(if v.last_chapter(b) == 1 {
                    Accuracy::BookVerse
                } else {
                    Accuracy::BookChapter
                }),
            },
            3 => {
                if book_of(v, part(parts, 0)).is_some() {
                    check_valid_number(part(parts, 1))?;
                    check_valid_number(part(parts, 2))?;
                    return Ok(Accuracy::BookVerse);
                }
                too_many()
            }
            _ => too_many(),
        }
    }

    fn create_start(
        self,
        v: &Versification,
        basis: Option<&Basis>,
        parts: &[String],
    ) -> Result<Pos> {
        let missing_book = || -> Result<Pos> { err("Book must not be null") };
        match self {
            Accuracy::BookVerse => {
                let Some(book) = book_of(v, part(parts, 0)) else {
                    return missing_book();
                };
                let sub = sub_identifier(parts);
                let has_sub = sub.is_some();
                let (chapter, verse);
                if (has_sub && parts.len() == 4) || (!has_sub && parts.len() == 3) {
                    chapter = get_chapter(v, book, part(parts, 1))?;
                    verse = get_verse(v, book, chapter, part(parts, 2))?;
                } else {
                    chapter = 1;
                    verse = get_verse(v, book, chapter, part(parts, 1))?;
                }
                Ok(Pos {
                    book,
                    chapter,
                    verse,
                })
            }
            Accuracy::BookChapter => {
                let Some(book) = book_of(v, part(parts, 0)) else {
                    return missing_book();
                };
                Ok(Pos {
                    book,
                    chapter: get_chapter(v, book, part(parts, 1))?,
                    verse: 0,
                })
            }
            Accuracy::BookOnly => {
                let Some(book) = book_of(v, part(parts, 0)) else {
                    return missing_book();
                };
                Ok(Pos {
                    book,
                    chapter: 0,
                    verse: 0,
                })
            }
            Accuracy::ChapterVerse => {
                let Some(b) = basis else {
                    return err("Book is missing");
                };
                let book = b.end.book;
                let chapter = get_chapter(v, book, part(parts, 0))?;
                Ok(Pos {
                    book,
                    chapter,
                    verse: get_verse(v, book, chapter, part(parts, 1))?,
                })
            }
            Accuracy::ChapterOnly => {
                let Some(b) = basis else {
                    return err("Book is missing");
                };
                let book = b.end.book;
                Ok(Pos {
                    book,
                    chapter: get_chapter(v, book, part(parts, 0))?,
                    verse: 0,
                })
            }
            Accuracy::VerseOnly => {
                let Some(b) = basis else {
                    return err("Book and chapter are missing");
                };
                let (book, chapter) = (b.end.book, b.end.chapter);
                Ok(Pos {
                    book,
                    chapter,
                    verse: get_verse(v, book, chapter, part(parts, 0))?,
                })
            }
        }
    }

    fn create_end(self, v: &Versification, start: Pos, parts: &[String]) -> Result<Pos> {
        let missing_book = || -> Result<Pos> { err("Book must not be null") };
        match self {
            Accuracy::BookVerse => self.create_start(v, None, parts),
            Accuracy::BookChapter => {
                let Some(book) = book_of(v, part(parts, 0)) else {
                    return missing_book();
                };
                let chapter = get_chapter(v, book, part(parts, 1))?;
                Ok(Pos {
                    book,
                    chapter,
                    verse: v.last_verse(book, chapter),
                })
            }
            Accuracy::BookOnly => {
                let Some(book) = book_of(v, part(parts, 0)) else {
                    return missing_book();
                };
                let chapter = v.last_chapter(book);
                Ok(Pos {
                    book,
                    chapter,
                    verse: v.last_verse(book, chapter),
                })
            }
            Accuracy::ChapterVerse => {
                let book = start.book;
                let chapter = get_chapter(v, book, part(parts, 0))?;
                Ok(Pos {
                    book,
                    chapter,
                    verse: get_verse(v, book, chapter, part(parts, 1))?,
                })
            }
            Accuracy::ChapterOnly => {
                let book = start.book;
                let chapter = get_chapter(v, book, part(parts, 0))?;
                Ok(Pos {
                    book,
                    chapter,
                    verse: v.last_verse(book, chapter),
                })
            }
            Accuracy::VerseOnly => {
                let (book, chapter) = (start.book, start.chapter);
                Ok(Pos {
                    book,
                    chapter,
                    verse: get_verse(v, book, chapter, part(parts, 0))?,
                })
            }
        }
    }
}

fn check_pos(v: &Versification, p: Pos) -> Result<()> {
    validate(v, Some(p.book), p.chapter, p.verse)
}

#[expect(
    clippy::many_single_char_names,
    reason = "the two ends of a range, as JSword names them"
)]
/// `VerseRangeFactory.fromString`: one range such as `John 3:16-18`. Returns ordinals (start, end), ordered.
fn parse_range(
    v: &'static Versification,
    original: &str,
    basis: Option<&Basis>,
) -> Result<(u32, u32, Basis)> {
    let parts: Vec<&str> = if original.is_empty() {
        Vec::new()
    } else {
        original.split('-').collect()
    };
    let (a, b) = match parts.as_slice() {
        [one] => (*one, *one),
        [from, to] => (*from, *to),
        _ => {
            return err(format!("A verse range cannot have more than 2 parts. (Parts are separated by -) Given {original}"));
        }
    };
    let start_parts = tokenize(a)?;
    let acc_start = Accuracy::from_text(v, original, &start_parts, None, basis)?;
    let start = acc_start.create_start(v, basis, &start_parts)?;
    check_pos(v, start)?;
    let end_parts = if a == b {
        start_parts.clone()
    } else {
        tokenize(b)?
    };
    let acc_end = Accuracy::from_text(v, original, &end_parts, Some(acc_start), basis)?;
    let end = acc_end.create_end(v, start, &end_parts)?;
    check_pos(v, end)?;
    let (so, eo) = (
        v.ordinal(start.book, start.chapter, start.verse),
        v.ordinal(end.book, end.chapter, end.verse),
    );
    let (s, e) = if eo < so { (end, start) } else { (start, end) };
    let (so, eo) = (so.min(eo), so.max(eo));
    let whole_chapter = s.book == e.book
        && s.chapter == e.chapter
        && is_start_of_chapter(s)
        && is_end_of_chapter(v, e);
    Ok((
        so,
        eo,
        Basis {
            end: e,
            whole_chapter,
        },
    ))
}

/// `PassageKeyFactory.normalize`: insert separators between run-together numbers, such as `John3 16`.
pub(crate) fn normalize_reference(r: &str) -> String {
    let c: Vec<char> = r.chars().collect();
    let mut buf = String::new();
    let mut was_number_or_marker = false;
    let mut i = 0;
    while let Some(&cur) = c.get(i) {
        let is_number = cur.is_ascii_digit();
        let is_marker = cur == '$' || (cur == 'f' && c.get(i + 1) == Some(&'f'));
        let is_nm = is_number || is_marker;
        if was_number_or_marker {
            if is_number {
                buf.push_str(", ");
            } else if is_marker {
                buf.push('-');
            } else if cur.is_alphabetic() {
                buf.push(' ');
            }
            was_number_or_marker = false;
        }
        if is_nm {
            was_number_or_marker = true;
            buf.push(cur);
            i += 1;
            if cur == 'f' {
                buf.push('f');
                i += 1;
            } else if cur != '$' {
                while let Some(&digit) = c.get(i).filter(|d| d.is_ascii_digit()) {
                    buf.push(digit);
                    i += 1;
                }
            }
            while c.get(i).is_some_and(|w| w.is_whitespace()) {
                i += 1;
            }
        } else {
            buf.push(cur);
            i += 1;
        }
    }
    buf
}

/// `AbstractPassage.addVerses`: a list of ranges separated by `,` or `;`.
pub(crate) fn parse_list(v: &'static Versification, refs: &str) -> Result<Vec<(u32, u32)>> {
    parse_ranges(v, refs, None)
}

/// The ranges of the parts of a list that can be read from a verse, passing over the rest.
pub(crate) fn parse_readable(v: &'static Versification, refs: &str, verse: Pos) -> Vec<(u32, u32)> {
    let mut basis = Some(Basis {
        end: verse,
        whole_chapter: is_start_of_chapter(verse) && is_end_of_chapter(v, verse),
    });
    let mut out = Vec::new();
    for p in refs.split([',', ';', '\n', '\r', '\t']).map(jtrim) {
        if p.is_empty() {
            continue;
        }
        match parse_range(v, p, basis.as_ref()) {
            Ok((s, e, b)) => {
                out.push((s, e));
                basis = Some(b);
            }
            // It may have named another book.
            Err(_) if p.chars().any(char::is_alphabetic) => basis = None,
            Err(_) => {}
        }
    }
    out
}

/// [`parse_list`] read from a verse: its first range is relative to it, like any later one.
pub(crate) fn parse_list_from(
    v: &'static Versification,
    refs: &str,
    verse: Pos,
) -> Result<Vec<(u32, u32)>> {
    // The entry of a book or chapter introduction stands for the whole of it, so a bare number
    // there is a chapter.
    let basis = Basis {
        end: verse,
        whole_chapter: is_start_of_chapter(verse) && is_end_of_chapter(v, verse),
    };
    parse_ranges(v, refs, Some(basis))
}

fn parse_ranges(
    v: &'static Versification,
    refs: &str,
    mut basis: Option<Basis>,
) -> Result<Vec<(u32, u32)>> {
    let parts: Vec<&str> = refs
        .split([',', ';', '\n', '\r', '\t'])
        .filter(|p| !p.is_empty())
        .collect();
    let mut out = Vec::new();
    for p in parts {
        let (s, e, b) = parse_range(v, jtrim(p), basis.as_ref())?;
        out.push((s, e));
        basis = Some(b);
    }
    Ok(out)
}

fn jtrim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}
