//! Reading: books, chapters, typed references and moving a place between versions.
//!
//! Everything here is a method of [`Library`]. A module is opened once and kept (see
//! [`Library::handle`]); `jsword-rs` reads only the block a verse is in, so a chapter never loads
//! the whole module. The chapter itself is assembled verse by verse into the view tree of
//! [`crate::view`].

use crate::count::count;
use crate::sync::Locked;
use std::sync::{Arc, OnceLock};

use jsword_rs::books;
use jsword_rs::mapping::map_verse;
use jsword_rs::module::ModuleInfo;
use jsword_rs::osis::Document;
use jsword_rs::passage::Passage;
use jsword_rs::reference::VerseKey;
use jsword_rs::storage::FsStorage;
use jsword_rs::sword::Module;
use jsword_rs::versification::{Testament, Versification};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{Error, ErrorCode, Result};
use crate::library::{kind_of, Library, ModuleKind};
use crate::study::{augmented, matched};
use crate::view::{self, Block};

/// The most versions shown side by side.
pub const MAX_VERSIONS: usize = 6;

/// A place in a Bible, in the numbering of the version it was made for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// OSIS book id: `Gen`, `John`, `1Cor`.
    pub book: String,
    pub chapter: u32,
    /// The verse to bring into view. `None` opens the chapter at its top.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub verse: Option<u32>,
    /// The last verse of a range that starts at `verse`, in the same chapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub verse_end: Option<u32>,
}

impl Place {
    #[must_use]
    pub fn chapter(book: &str, chapter: u32) -> Place {
        Place {
            book: book.to_owned(),
            chapter,
            verse: None,
            verse_end: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BookTestament {
    Ot,
    Nt,
}

/// One book of a version, for the book list and the pickers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BookInfo {
    pub osis: String,
    pub name: String,
    pub short_name: String,
    pub chapters: u32,
    /// Verses in each chapter, so the verse picker needs no further call.
    pub verses: Vec<u32>,
    pub testament: BookTestament,
    /// False when the module holds no text for this book (a New Testament module has no Genesis).
    pub has_text: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Ltr,
    Rtl,
}

/// A chapter, ready to draw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Chapter {
    pub module: String,
    pub book: String,
    pub book_name: String,
    pub chapter: u32,
    /// `John 3`.
    pub title: String,
    /// The previous chapter with text, across books. `None` at the start of the Bible.
    pub previous: Option<Place>,
    /// The next chapter with text, across books. `None` at the end of the Bible.
    pub next: Option<Place>,
    pub direction: Direction,
    /// The module's `Lang` (`en`, `grc`, `hbo`).
    pub language: String,
    /// The book's introduction; only on chapter 1, empty otherwise.
    pub intro: Vec<Block>,
    pub blocks: Vec<Block>,
    /// The module has no text for this chapter.
    pub empty: bool,
    /// How many verses needed a repair when they were parsed.
    pub warnings: u32,
}

/// An opened module, kept by the library.
pub struct Handle {
    pub(crate) module: Module,
    pub(crate) kind: ModuleKind,
    pub(crate) description: String,
    /// For each real book of the versification, whether the module has text for it.
    has_text: OnceLock<Vec<bool>>,
}

impl Handle {
    /// A verse's document as the app reads it: its Strong's numbers with STEP's letters.
    pub(crate) fn read_doc(&self, ordinal: u32) -> jsword_rs::error::Result<Document> {
        let mut doc = self.module.read_ordinal_doc(ordinal)?;
        augmented::apply(&mut doc, self.v11n(), ordinal);
        Ok(doc)
    }
}

/// The books of a versification that hold text of the Bible: not the `Intro.*` slots.
fn real_books(v: &Versification) -> impl Iterator<Item = &jsword_rs::versification::BookEntry> {
    v.books.iter().filter(|b| !b.osis.starts_with("Intro."))
}

pub(crate) fn read_err(module: &str, e: jsword_rs::error::Error) -> Error {
    use jsword_rs::error::Error as J;
    match e {
        J::KeyNeeded { .. } => Error::new(
            ErrorCode::NeedsKey,
            format!("{module} needs a key before it can be read."),
        ),
        J::Unsupported { what, .. } => Error::new(
            ErrorCode::UnreadableModule,
            format!("{module} is in a format the app cannot show yet: {what}."),
        ),
        J::NoSuchKey(m) => Error::new(ErrorCode::InvalidReference, m),
        other => Error::new(
            ErrorCode::UnreadableModule,
            format!("{module} cannot be read: {other}."),
        ),
    }
}

pub(crate) fn name_of(osis: &str) -> String {
    let n = books::preferred_name(osis);
    if n.is_empty() { osis } else { n }.to_owned()
}

impl Handle {
    pub(crate) fn id(&self) -> &str {
        self.module.id()
    }

    pub(crate) fn v11n(&self) -> &'static Versification {
        self.module.versification()
    }

    /// Right to left for a module whose conf says `Direction=RtoL`.
    pub(crate) fn direction(&self) -> Direction {
        if self
            .module
            .conf()
            .get("Direction")
            .is_some_and(|d| d.eq_ignore_ascii_case("RtoL"))
        {
            Direction::Rtl
        } else {
            Direction::Ltr
        }
    }

    /// The module's `Lang`, `en` when it names none.
    pub(crate) fn language(&self) -> String {
        self.module.conf().get("Lang").unwrap_or("en").to_owned()
    }

    /// Whether a verse has text. Reads one entry.
    fn verse_has_text(&self, ordinal: u32) -> Result<bool> {
        self.module
            .read_ordinal_bytes(ordinal)
            .map(|b| b.iter().any(|c| !c.is_ascii_whitespace()))
            .map_err(|e| read_err(self.id(), e))
    }

    /// Per real book: does the module have text? A book counts when the first verse of any of its
    /// chapters has text. Stops at the first one found, so a complete module reads one entry per
    /// book.
    fn books_with_text(&self) -> Result<&Vec<bool>> {
        if let Some(v) = self.has_text.get() {
            return Ok(v);
        }
        let v11n = self.v11n();
        let mut out = Vec::new();
        for b in real_books(v11n) {
            let mut found = false;
            for chapter in 1..count(b.last_verse.len()) {
                if v11n.last_verse(&b.osis, chapter) == 0 {
                    continue;
                }
                let ordinal = v11n.ordinal(&b.osis, chapter, 1);
                if self.verse_has_text(ordinal)? {
                    found = true;
                    break;
                }
            }
            out.push(found);
        }
        Ok(self.has_text.get_or_init(|| out))
    }
}

impl Library {
    /// The opened module, from the cache or opened now.
    pub(crate) fn handle(&self, id: &str) -> Result<Arc<Handle>> {
        let h = self.opened_module(id)?;
        if h.kind != ModuleKind::Bible {
            return Err(Error::new(
                ErrorCode::Module,
                format!("{id} is not a Bible, so it cannot be read here."),
            ));
        }
        Ok(h)
    }

    /// The opened module of any readable kind, from the cache or opened now.
    pub(crate) fn opened_module(&self, id: &str) -> Result<Arc<Handle>> {
        if let Some(h) = self.cache().locked().get(id) {
            return Ok(h.clone());
        }
        let infos = self.discover()?;
        let Some(info) = infos.iter().find(|i| i.id() == id) else {
            return Err(Error::new(
                ErrorCode::ModuleNotFound,
                format!("No module named {id} is installed."),
            ));
        };
        let handle = Arc::new(self.open_handle(info)?);
        self.cache().locked().insert(id.to_owned(), handle.clone());
        Ok(handle)
    }

    fn open_handle(&self, info: &ModuleInfo) -> Result<Handle> {
        let id = info.id();
        let kind = kind_of(info);
        if !matches!(
            kind,
            ModuleKind::Bible | ModuleKind::Lexicon | ModuleKind::Commentary
        ) {
            return Err(Error::new(
                ErrorCode::Module,
                format!("{id} is a kind of module that cannot be read here."),
            ));
        }
        let module = Module::open(Arc::new(FsStorage::new(self.root())), info)
            .map_err(|e| read_err(id, e))?;
        Ok(Handle {
            module,
            kind,
            description: info.conf.get("Description").unwrap_or(id).to_owned(),
            has_text: OnceLock::new(),
        })
    }

    /// The books of a version in its order, with their chapter and verse counts.
    pub fn books(&self, module: &str) -> Result<Vec<BookInfo>> {
        let h = self.handle(module)?;
        let v11n = h.v11n();
        let has_text = h.books_with_text()?;
        Ok(real_books(v11n)
            .zip(has_text)
            .map(|(b, &has_text)| BookInfo {
                osis: b.osis.clone(),
                name: name_of(&b.osis),
                short_name: books::short_name(&b.osis).to_owned(),
                chapters: count(b.last_verse.len()) - 1,
                verses: b.last_verse.get(1..).unwrap_or_default().to_vec(),
                testament: match v11n.testament(b.chapter_starts.get(1).copied().unwrap_or(0)) {
                    Testament::Old => BookTestament::Ot,
                    Testament::New => BookTestament::Nt,
                },
                has_text,
            })
            .collect())
    }

    /// A chapter of a Bible, assembled verse by verse into blocks.
    pub fn chapter(&self, module: &str, book: &str, chapter: u32) -> Result<Chapter> {
        let h = self.handle(module)?;
        let v11n = h.v11n();
        check_place(&h, book, chapter)?;

        let read = |ordinal: u32| h.read_doc(ordinal).map_err(|e| read_err(h.id(), e));
        let mut verses = Vec::new();
        for verse in 0..=v11n.last_verse(book, chapter) {
            verses.push((verse, read(v11n.ordinal(book, chapter, verse))?));
        }
        let mut built = view::build(&verses);
        matched::apply(h.id(), v11n, &mut built.blocks, &|verse| {
            Some(v11n.ordinal(book, chapter, verse))
        });
        let intro = if chapter == 1 {
            let doc = read(v11n.ordinal(book, 0, 0))?;
            view::build(&[(0, doc)])
        } else {
            view::Built {
                blocks: Vec::new(),
                warnings: 0,
            }
        };
        let (previous, next) = Self::neighbours(&h, book, chapter)?;
        Ok(Chapter {
            module: h.id().to_owned(),
            book: book.to_owned(),
            book_name: name_of(book),
            chapter,
            title: format!("{} {chapter}", name_of(book)),
            previous,
            next,
            direction: h.direction(),
            language: h.language(),
            empty: !view::has_verses(&built.blocks),
            warnings: built.warnings + intro.warnings,
            intro: intro.blocks,
            blocks: built.blocks,
        })
    }

    /// The chapters before and after, skipping books the module has no text for.
    pub(crate) fn neighbours(
        h: &Handle,
        book: &str,
        chapter: u32,
    ) -> Result<(Option<Place>, Option<Place>)> {
        let v11n = h.v11n();
        let has_text = h.books_with_text()?;
        let list: Vec<(&str, bool)> = real_books(v11n)
            .zip(has_text)
            .map(|(b, &t)| (b.osis.as_str(), t))
            .collect();
        let at = list.iter().position(|(o, _)| *o == book).unwrap_or(0);
        let previous = if chapter > 1 {
            Some(Place::chapter(book, chapter - 1))
        } else {
            list.iter()
                .take(at)
                .rev()
                .find(|(_, t)| *t)
                .map(|(o, _)| Place::chapter(o, v11n.last_chapter(o)))
        };
        let next = if chapter < v11n.last_chapter(book) {
            Some(Place::chapter(book, chapter + 1))
        } else {
            list.iter()
                .skip(at + 1)
                .find(|(_, t)| *t)
                .map(|(o, _)| Place::chapter(o, 1))
        };
        Ok((previous, next))
    }

    /// Turn typed text into a place in the numbering of `module`: `Jn 3:16`, `John 3`, `Psalms`,
    /// `John 3:16-18`. A chapter alone gives no verse, a book alone gives its first chapter, and
    /// a range gives its first verse and its end. Text that is not a reference, or names a place
    /// the version does not have, fails with `invalid_reference` and says what is wrong.
    pub fn resolve_reference(&self, module: &str, text: &str) -> Result<Place> {
        let h = self.handle(module)?;
        let v11n = h.v11n();
        let text = text.trim();
        let place = match VerseKey::parse(v11n, text) {
            Ok(key) => Place {
                book: key.book().to_owned(),
                chapter: key.chapter().max(1),
                verse: (key.verse() > 0).then(|| key.verse()),
                verse_end: None,
            },
            Err(_) => match Passage::parse(v11n, text) {
                Ok(p) => {
                    let Some(&(start, end)) = p.ranges().first() else {
                        return Err(not_a_reference(v11n, text));
                    };
                    let (book, chapter, verse) = v11n.decode_ordinal(start);
                    let (end_book, end_chapter, end_verse) = v11n.decode_ordinal(end);
                    Place {
                        book: book.to_owned(),
                        chapter: chapter.max(1),
                        verse: (verse > 0).then_some(verse),
                        verse_end: (verse > 0
                            && end_book == book
                            && end_chapter == chapter
                            && end_verse > verse)
                            .then_some(end_verse),
                    }
                }
                Err(_) => return Err(not_a_reference(v11n, text)),
            },
        };
        check_place(&h, &place.book, place.chapter)?;
        Ok(place)
    }

    /// The place in `to` that corresponds to `place` in `from`, through the verse mapping when
    /// the two numberings differ. Fails with `no_such_book` when `to` has no such book, and with
    /// `invalid_reference` when the verse has no counterpart there.
    pub fn convert_place(&self, from: &str, to: &str, place: &Place) -> Result<Place> {
        let hf = self.handle(from)?;
        let ht = self.handle(to)?;
        convert(hf.v11n(), &ht, place)
    }

    /// The place in `to` for a place given in the KJV's numbering, as STEP's lexicons give verses.
    pub fn place_from_kjv(&self, to: &str, place: &Place) -> Result<Place> {
        convert(Versification::kjv(), &*self.handle(to)?, place)
    }
}

pub(crate) fn no_such_book(h: &Handle, book: &str) -> Error {
    Error::new(
        ErrorCode::NoSuchBook,
        format!("{} has no book {}.", h.description, name_of(book)),
    )
}

/// The book and chapter must exist in the module's numbering.
pub(crate) fn check_place(h: &Handle, book: &str, chapter: u32) -> Result<()> {
    let v11n = h.v11n();
    if book.starts_with("Intro.") || !v11n.contains_book(book) {
        return Err(no_such_book(h, book));
    }
    let last = v11n.last_chapter(book);
    if chapter == 0 || chapter > last {
        return Err(Error::new(
            ErrorCode::InvalidReference,
            format!(
                "{} has {last} chapter{}, so chapter {chapter} does not exist.",
                name_of(book),
                if last == 1 { "" } else { "s" }
            ),
        ));
    }
    Ok(())
}

/// Say what is wrong with text that is not a usable reference. When the start is a book of this
/// version, say what the book has.
fn not_a_reference(v11n: &Versification, text: &str) -> Error {
    let starts: Vec<usize> = text
        .char_indices()
        .filter(|(i, c)| {
            c.is_ascii_digit()
                && text
                    .get(..*i)
                    .and_then(|before| before.chars().last())
                    .is_none_or(|p| p.is_whitespace() || p == '.')
        })
        .map(|(i, _)| i)
        .collect();
    for i in starts {
        let Some((name, rest)) = text.split_at_checked(i) else {
            continue;
        };
        let name = name.trim_end_matches(['.', ' ']);
        if !name.chars().any(char::is_alphabetic) {
            continue;
        }
        let Some(book) = books::find_book(name) else {
            continue;
        };
        if !v11n.contains_book(book) {
            break;
        }
        let mut nums = rest
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .map(|s| s.parse::<u32>().unwrap_or(u32::MAX));
        let last = v11n.last_chapter(book);
        if let Some(chapter) = nums.next() {
            if chapter == 0 || chapter > last {
                return Error::new(
                    ErrorCode::InvalidReference,
                    format!(
                        "{} has {last} chapter{}, so chapter {chapter} does not exist.",
                        name_of(book),
                        if last == 1 { "" } else { "s" }
                    ),
                );
            }
            let lv = v11n.last_verse(book, chapter);
            if let Some(verse) = nums.next().filter(|v| *v == 0 || *v > lv) {
                return Error::new(
                    ErrorCode::InvalidReference,
                    format!(
                        "{} {chapter} has {lv} verse{}, so verse {verse} does not exist.",
                        name_of(book),
                        if lv == 1 { "" } else { "s" }
                    ),
                );
            }
        }
        break;
    }
    Error::new(
        ErrorCode::InvalidReference,
        format!("\u{201c}{text}\u{201d} is not a reference. Try a book and chapter, such as John 3 or Jn 3:16."),
    )
}

/// `place` of the numbering `vf` as a place of the Bible `ht`.
fn convert(vf: &'static Versification, ht: &Handle, place: &Place) -> Result<Place> {
    let vt = ht.v11n();
    if !vt.contains_book(&place.book) {
        return Err(no_such_book(ht, &place.book));
    }
    // A book the old version does not have cannot be mapped: the place goes over as it is.
    if vf.name == vt.name || !vf.contains_book(&place.book) {
        return Ok(place.clone());
    }
    let map_one = |verse: u32| -> Result<Option<(String, u32, u32)>> {
        let key = VerseKey::new(vf, &place.book, place.chapter, verse)
            .map_err(|e| read_err(ht.id(), e))?;
        let mapped = map_verse(&key, vt).map_err(|e| read_err(ht.id(), e))?;
        let first = mapped
            .verses()
            .next()
            .map(|k| (k.book().to_owned(), k.chapter(), k.verse()));
        Ok(first)
    };
    let probe = place.verse.unwrap_or(1);
    let Some((book, chapter, verse)) = map_one(probe)? else {
        return Err(Error::new(
            ErrorCode::InvalidReference,
            format!(
                "{} {} has no counterpart in {}.",
                name_of(&place.book),
                place.chapter,
                ht.description
            ),
        ));
    };
    let verse_end = match (place.verse, place.verse_end) {
        (Some(_), Some(end)) => map_one(end)?
            .filter(|(b, c, v)| *b == book && *c == chapter && *v > verse)
            .map(|(_, _, v)| v),
        _ => None,
    };
    Ok(Place {
        book,
        chapter: chapter.max(1),
        verse: place.verse.map(|_| verse),
        verse_end,
    })
}
