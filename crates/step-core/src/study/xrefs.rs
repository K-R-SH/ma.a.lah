//! Cross-references for a verse: the rows of the passage tables and the verse's entry in the
//! Treasury of Scripture Knowledge (TSK), and the words of a referenced passage for its preview.

use std::collections::BTreeMap;
use std::sync::Arc;

use jsword_rs::mapping::{map_passage, map_verse};
use jsword_rs::osis::Node;
use jsword_rs::passage::Passage;
use jsword_rs::reference::VerseKey;
use jsword_rs::versification::Versification;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{Error, ErrorCode, Result};
use crate::library::{kind_of, Library, ModuleKind};
use crate::reading::{check_place, name_of, read_err, Handle, Place};
use crate::study::{related_passages, PassageTable};
use crate::view::{self, Inline};

/// The module that gives most verses their cross-references. It comes with the app and can be
/// removed.
pub const TSK: &str = "TSK";

/// The most verses a preview shows.
const MAX_PREVIEW: usize = 10;

/// About how much of a verse a list of references shows; the screen cuts it to its width.
const MAX_FIRST_WORDS: usize = 120;

/// A passage that can be opened, written in the numbering of the Bible being read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PassageRef {
    /// `Matthew 4:7,10`.
    pub label: String,
    /// Space-separated OSIS references, for [`Library::passage_text`].
    pub target: String,
}

/// One row of a passage table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PassageGroup {
    pub table: PassageTable,
    /// The name of the event or list; quotations have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    pub passages: Vec<PassageRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CrossReferences {
    pub groups: Vec<PassageGroup>,
    /// Whether TSK is installed.
    pub installed: bool,
    /// TSK's entry as written; a `reference` with a target holds its label as its text. Empty
    /// when the verse has no entry.
    pub entry: Vec<Inline>,
    /// The first words of each passage above, by its target. A passage that no installed Bible
    /// has is left out.
    pub first_words: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct PreviewVerse {
    pub chapter: u32,
    pub verse: u32,
    pub text: String,
}

/// The words of a referenced passage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PassageText {
    pub label: String,
    /// The Bible quoted: the one asked for, or another when that one does not have the passage.
    pub module: String,
    /// Where "Open passage" goes, in the numbering of `module`.
    pub place: Place,
    pub verses: Vec<PreviewVerse>,
    /// Whether the passage has more verses than these.
    pub more: bool,
}

fn write_to(out: &mut String, text: std::fmt::Arguments<'_>) {
    out.push_str(&text.to_string());
}

/// `Matthew 4:7,10`, `Matthew 14:16-21`, `Genesis 1:1-2:3`, `Psalms 23`.
fn label(passage: &Passage) -> String {
    let v11n = passage.versification();
    let mut out = String::new();
    let mut at: Option<(&str, u32)> = None;
    for &(mut from, mut to) in passage.ranges() {
        // A range that starts at a book's introduction, or ends at any introduction, starts and
        // ends, to a reader, at the verses inside it.
        while from < to && v11n.decode_ordinal(from).1 == 0 {
            from += 1;
        }
        while to > from && v11n.decode_ordinal(to).2 == 0 {
            to -= 1;
        }
        let (book, chapter, verse) = v11n.decode_ordinal(from);
        let (end_book, end_chapter, end_verse) = v11n.decode_ordinal(to);
        // A chapter's introduction says nothing beside verses of the same chapter.
        if from == to && verse == 0 && has_verses_of(passage, book, chapter) {
            continue;
        }
        let whole_chapter = verse <= 1
            && book == end_book
            && chapter == end_chapter
            && end_verse == v11n.last_verse(book, chapter)
            && end_verse > 1;
        let same_chapter = at == Some((book, chapter));
        if same_chapter {
            out.push(',');
        } else {
            if !out.is_empty() {
                out.push_str("; ");
            }
            // Chapters from start to end are named alone: `Joshua 14-21`.
            if verse <= 1
                && (book, chapter) != (end_book, end_chapter)
                && end_verse == v11n.last_verse(end_book, end_chapter)
            {
                write_to(&mut out, format_args!("{} {chapter}", name_of(book)));
                if book == end_book {
                    write_to(&mut out, format_args!("-{end_chapter}"));
                } else {
                    write_to(
                        &mut out,
                        format_args!(" - {} {end_chapter}", name_of(end_book)),
                    );
                }
                at = None;
                continue;
            }
            write_to(&mut out, format_args!("{} {chapter}", name_of(book)));
            if !whole_chapter {
                out.push(':');
            }
        }
        if !whole_chapter {
            // A range from a chapter's introduction starts, to a reader, at its first verse.
            let first = if from == to { verse } else { verse.max(1) };
            out.push_str(&first.to_string());
            if from != to && (end_book, end_chapter, end_verse) != (book, chapter, first) {
                if book != end_book {
                    write_to(
                        &mut out,
                        format_args!(" - {} {end_chapter}:{end_verse}", name_of(end_book)),
                    );
                } else if chapter != end_chapter {
                    write_to(&mut out, format_args!("-{end_chapter}:{end_verse}"));
                } else {
                    write_to(&mut out, format_args!("-{end_verse}"));
                }
            }
        }
        at = (book == end_book && chapter == end_chapter && !whole_chapter)
            .then_some((book, chapter));
    }
    out
}

/// Whether the passage has verses of a chapter, besides its introduction.
fn has_verses_of(passage: &Passage, book: &str, chapter: u32) -> bool {
    let v11n = passage.versification();
    passage.ranges().iter().any(|&(from, to)| {
        let start = v11n.decode_ordinal(from);
        let end = v11n.decode_ordinal(to);
        (start.0, start.1) == (book, chapter) && (start.2 > 0 || to > from)
            || (end.0, end.1) == (book, chapter) && end.2 > 0
    })
}

fn reference_of(passage: &Passage) -> PassageRef {
    PassageRef {
        label: label(passage),
        target: passage.osis_ref(),
    }
}

/// The book a list of references starts in: `Matt` of `Matt.4.7 Matt.4.10`.
fn first_book(target: &str) -> &str {
    target.split(['.', ' ', '-']).next().unwrap_or_default()
}

/// A reference list in the numbering of `v11n`, or in the KJV's when `v11n` has no such book, as
/// a Hebrew Bible has no Matthew. `None` when it cannot be read.
fn read_target(v11n: &'static Versification, target: &str) -> Option<Passage> {
    // A module may name its work: `Bible:John.1.1`.
    let plain: Vec<&str> = target
        .split_whitespace()
        .map(|part| part.rsplit(':').next().unwrap_or(part))
        .collect();
    let plain = plain.join(" ");
    let v11n = if v11n.contains_book(first_book(&plain)) {
        v11n
    } else {
        Versification::kjv()
    };
    Passage::parse(v11n, &plain).ok().filter(|p| !p.is_empty())
}

/// The same passage in the numbering of `to`. One `to` has no book for stays as it is.
fn in_numbering(passage: Passage, to: &'static Versification) -> jsword_rs::Result<Passage> {
    if passage.versification().name == to.name {
        return Ok(passage);
    }
    if passage
        .verses()
        .next()
        .is_some_and(|v| to.contains_book(v.book()))
    {
        let mapped = map_passage(&passage, to)?;
        if !mapped.is_empty() {
            return Ok(without_lone_introductions(mapped));
        }
    }
    Ok(passage)
}

/// Leave out a chapter's introduction, verse 0, when none of its verses came with it: mapping a
/// whole chapter of the KJV can leave one behind in a Hebrew Bible, with nothing to show. One
/// inside a range stays, so that the range is not cut in two.
fn without_lone_introductions(passage: Passage) -> Passage {
    let v11n = passage.versification();
    let lone = |ordinal: u32| {
        let (book, chapter, verse) = v11n.decode_ordinal(ordinal);
        verse == 0 && !has_verses_of(&passage, book, chapter)
    };
    let mut kept = Passage::empty(v11n);
    for &(mut from, mut to) in passage.ranges() {
        while from < to && lone(from) {
            from += 1;
        }
        while to > from && lone(to) {
            to -= 1;
        }
        if !(from == to && lone(from)) {
            kept.add_range(from, to);
        }
    }
    if kept.is_empty() {
        passage
    } else {
        kept
    }
}

/// The ranges of a passage gathered by the chapter they start in, so that each chapter of a long
/// list can be opened by itself.
fn by_chapter(passage: &Passage) -> Vec<Passage> {
    let v11n = passage.versification();
    let mut out: Vec<Passage> = Vec::new();
    let mut at = None;
    for &(from, to) in passage.ranges() {
        let (book, chapter, _) = v11n.decode_ordinal(from);
        let here = Some((book, chapter));
        match out.last_mut() {
            Some(last) if at == here => last.add_range(from, to),
            _ => {
                let mut next = Passage::empty(v11n);
                next.add_range(from, to);
                out.push(next);
                at = here;
            }
        }
    }
    out
}

/// A list without TSK's `*marg:`, `*title` and `*Gr:`, which point at the margin, a psalm's title
/// or the Greek. `JSword` reads them as Mark and Titus.
fn without_marks(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut mark = false;
    for c in text.chars() {
        mark = c == '*' || (mark && (c.is_alphabetic() || c == '.' || c == ':'));
        if !mark {
            out.push(c);
        }
    }
    // `*title, marg:` leaves a second mark without its star: words and a colon, no number.
    let kept: String = out
        .split_inclusive([';', ','])
        .filter(|part| {
            let part = part.trim_end_matches([';', ',']).trim();
            !part.ends_with(':') || part.chars().any(|c| c.is_ascii_digit())
        })
        .collect();
    kept.trim_end_matches([';', ',', ' ']).to_owned()
}

/// The passage of one list of the entry for `at`. The target is `JSword`'s reading of the list;
/// the words are read again when they hold a mark, or a part that `JSword` gave up the whole list
/// for.
fn passage_of(
    target: Option<&str>,
    words: &str,
    tsk: &'static Versification,
    at: &VerseKey,
) -> Option<Passage> {
    match target {
        Some(target) if !words.contains('*') => read_target(tsk, target),
        _ => {
            let words = without_marks(words);
            Passage::parse_from(tsk, &words, at)
                .ok()
                .or_else(|| Some(Passage::parse_readable_from(tsk, &words, at)))
                .filter(|p| !p.is_empty())
        }
    }
}

/// TSK's entry with each reference written for the Bible being read.
fn resolve(
    entry: Vec<Inline>,
    at: &VerseKey,
    tsk: &'static Versification,
    to: &'static Versification,
) -> jsword_rs::Result<Vec<Inline>> {
    let mut out = Vec::new();
    for piece in entry {
        let Inline::Reference { target, children } = piece else {
            out.push(piece);
            continue;
        };
        let words: String = children
            .iter()
            .filter_map(|c| match c {
                Inline::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        let Some(passage) = passage_of(target.as_deref(), &words, tsk, at) else {
            out.push(Inline::Reference {
                target: None,
                children,
            });
            continue;
        };
        let mapped = in_numbering(passage, to)?;
        for part in by_chapter(&mapped) {
            let reference = reference_of(&part);
            out.push(Inline::Reference {
                target: Some(reference.target),
                children: vec![Inline::Text {
                    text: reference.label,
                    marks: Vec::new(),
                }],
            });
        }
    }
    Ok(out)
}

/// The words of a verse, without its notes and headings.
fn words(nodes: &[Node]) -> String {
    fn go(node: &Node, out: &mut String) {
        match node {
            Node::Text { text } => out.push_str(text),
            Node::Note(_) | Node::Heading(_) => {}
            _ => node.children().iter().for_each(|c| go(c, out)),
        }
    }
    let mut out = String::new();
    for node in nodes {
        go(node, &mut out);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Library {
    /// What is known to relate to a verse of `module`.
    pub fn cross_references(
        &self,
        module: &str,
        book: &str,
        chapter: u32,
        verse: u32,
    ) -> Result<CrossReferences> {
        let h = self.handle(module)?;
        check_place(&h, book, chapter)?;
        let v11n = h.v11n();
        // A psalm's title, verse 0, goes with its first verse.
        let key =
            VerseKey::new(v11n, book, chapter, verse.max(1)).map_err(|e| read_err(module, e))?;

        let mut groups = Vec::new();
        for row in related_passages(&key).map_err(|e| read_err(module, e))? {
            groups.push(PassageGroup {
                table: row.table,
                title: row.title,
                passages: row.passages.iter().map(reference_of).collect(),
            });
        }

        let tsk = match self.opened_module(TSK) {
            Ok(tsk) => tsk,
            Err(e) if e.code == ErrorCode::ModuleNotFound => {
                let first_words = self.first_words(&h, &targets(&groups, &[]))?;
                return Ok(CrossReferences {
                    groups,
                    installed: false,
                    entry: Vec::new(),
                    first_words,
                });
            }
            Err(e) => return Err(e),
        };
        let entry = tsk_entry(&tsk, &key, v11n)?;
        let first_words = self.first_words(&h, &targets(&groups, &entry))?;
        Ok(CrossReferences {
            groups,
            installed: true,
            entry,
            first_words,
        })
    }

    /// The start of each passage, from the Bible that its preview would quote.
    fn first_words(&self, h: &Handle, targets: &[&str]) -> Result<BTreeMap<String, String>> {
        let mut out = BTreeMap::new();
        // Opened only when `h` lacks a passage, and then once for the whole list.
        let mut others: Option<Vec<Arc<Handle>>> = None;
        for &target in targets {
            let Some(passage) = read_target(h.v11n(), target) else {
                continue;
            };
            let mut found = first_verse(h, &passage)?;
            if found.is_none() {
                if others.is_none() {
                    others = Some(self.other_bibles(h.id())?);
                }
                // One that cannot be read is passed over.
                found = others
                    .iter()
                    .flatten()
                    .find_map(|other| first_verse(other, &passage).ok().flatten());
            }
            if let Some(words) = found {
                out.insert(target.to_owned(), start_of(&words));
            }
        }
        Ok(out)
    }

    /// The installed Bibles besides `module` that can be opened.
    fn other_bibles(&self, module: &str) -> Result<Vec<Arc<Handle>>> {
        Ok(self
            .discover()?
            .iter()
            .filter(|i| i.id() != module && kind_of(i) == ModuleKind::Bible && !i.needs_key())
            .filter_map(|i| self.handle(i.id()).ok())
            .collect())
    }

    /// The words of a referenced passage, at most ten verses of it.
    pub fn passage_text(&self, module: &str, target: &str) -> Result<PassageText> {
        let h = self.handle(module)?;
        let not_found = || {
            Error::new(
                ErrorCode::InvalidReference,
                "No installed Bible has this passage.",
            )
        };
        let passage = read_target(h.v11n(), target).ok_or_else(not_found)?;
        if let Some(text) = preview(&h, &passage)? {
            return Ok(text);
        }
        for other in self.other_bibles(module)? {
            // One that cannot be read is passed over.
            if let Ok(Some(text)) = preview(&other, &passage) {
                return Ok(text);
            }
        }
        Err(not_found())
    }
}

/// The targets of the table rows and of the references in the entry.
fn targets<'a>(groups: &'a [PassageGroup], entry: &'a [Inline]) -> Vec<&'a str> {
    let rows = groups
        .iter()
        .flat_map(|g| g.passages.iter().map(|p| p.target.as_str()));
    let written = entry.iter().filter_map(|piece| match piece {
        Inline::Reference { target, .. } => target.as_deref(),
        _ => None,
    });
    rows.chain(written).collect()
}

/// The words of the first verse of a passage that the Bible has.
fn first_verse(h: &Handle, passage: &Passage) -> Result<Option<String>> {
    let err = |e| read_err(h.id(), e);
    let v11n = h.v11n();
    let here = in_numbering(passage.clone(), v11n).map_err(err)?;
    if here.versification().name != v11n.name {
        return Ok(None);
    }
    for v in here.verses().filter(|v| v.verse() > 0).take(MAX_PREVIEW) {
        let ordinal = v11n.ordinal(v.book(), v.chapter(), v.verse());
        let doc = h.module.read_ordinal_doc(ordinal).map_err(err)?;
        let text = words(&doc.nodes);
        if !text.is_empty() {
            return Ok(Some(text));
        }
    }
    Ok(None)
}

/// The words a row has room for, cut between two of them.
fn start_of(text: &str) -> String {
    let Some((end, _)) = text.char_indices().nth(MAX_FIRST_WORDS) else {
        return text.to_owned();
    };
    let cut = text.get(..end).unwrap_or(text);
    let cut = cut.rsplit_once(' ').map_or(cut, |(whole, _)| whole);
    format!("{cut}…")
}

/// TSK's entry for a verse of the Bible numbered `v11n`.
fn tsk_entry(tsk: &Handle, key: &VerseKey, v11n: &'static Versification) -> Result<Vec<Inline>> {
    let err = |e| read_err(TSK, e);
    let numbering = tsk.v11n();
    if !numbering.contains_book(key.book()) {
        return Ok(Vec::new());
    }
    let mapped = map_verse(key, numbering).map_err(err)?;
    let Some(at) = mapped.verses().find(|v| v.verse() > 0) else {
        return Ok(Vec::new());
    };
    let ordinal = numbering.ordinal(at.book(), at.chapter(), at.verse());
    let doc = tsk.module.read_ordinal_doc(ordinal).map_err(err)?;
    resolve(view::inline_of(&doc.nodes), &at, numbering, v11n).map_err(err)
}

/// The passage as a Bible has it, or `None` when it has no words for it.
fn preview(h: &Handle, passage: &Passage) -> Result<Option<PassageText>> {
    let err = |e| read_err(h.id(), e);
    let v11n = h.v11n();
    let here = in_numbering(passage.clone(), v11n).map_err(err)?;
    if here.versification().name != v11n.name {
        return Ok(None);
    }
    let mut verses = Vec::new();
    let mut all = here.verses().filter(|v| v.verse() > 0);
    for v in all.by_ref().take(MAX_PREVIEW) {
        let ordinal = v11n.ordinal(v.book(), v.chapter(), v.verse());
        let doc = h.module.read_ordinal_doc(ordinal).map_err(err)?;
        let text = words(&doc.nodes);
        if !text.is_empty() {
            verses.push(PreviewVerse {
                chapter: v.chapter(),
                verse: v.verse(),
                text,
            });
        }
    }
    if verses.is_empty() {
        return Ok(None);
    }
    let more = all.next().is_some();
    let Some(&(from, to)) = here.ranges().first() else {
        return Ok(None);
    };
    let (book, chapter, verse) = v11n.decode_ordinal(from);
    let (end_book, end_chapter, end_verse) = v11n.decode_ordinal(to);
    let place = Place {
        book: book.to_owned(),
        chapter: chapter.max(1),
        verse: (verse > 0).then_some(verse),
        verse_end: (verse > 0 && end_book == book && end_chapter == chapter && end_verse > verse)
            .then_some(end_verse),
    };
    Ok(Some(PassageText {
        label: label(&here),
        module: h.id().to_owned(),
        place,
        verses,
        more,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labelled(reference: &str) -> String {
        label(&Passage::parse(Versification::kjv(), reference).expect("read"))
    }

    #[test]
    fn labels_group_the_verses_of_a_chapter() {
        assert_eq!(labelled("Matt.4.7 Matt.4.10"), "Matthew 4:7,10");
        assert_eq!(labelled("Matt.14.16-Matt.14.21"), "Matthew 14:16-21");
        assert_eq!(labelled("Gen.1.1-Gen.2.3"), "Genesis 1:1-2:3");
        assert_eq!(labelled("Ps.23.1-Ps.23.6"), "Psalms 23");
        assert_eq!(labelled("John.1.1 Rom.3.4"), "John 1:1; Romans 3:4");
    }

    #[test]
    fn a_range_of_chapters_has_no_verse_0() {
        assert_eq!(labelled("Josh.14-Josh.21"), "Joshua 14-21");
        assert_eq!(labelled("Zech.12-Zech.14"), "Zechariah 12-14");
    }

    #[test]
    fn an_introduction_is_not_shown_as_a_verse() {
        assert_eq!(labelled("Mic.5.0-Mic.5.1"), "Micah 5:1");
        assert_eq!(
            labelled("1Sam.21.0 1Sam.21.2-1Sam.21.15"),
            "1 Samuel 21:2-15"
        );
        assert_eq!(
            labelled("Lev.27.34-Num.1.1"),
            "Leviticus 27:34 - Numbers 1:1"
        );
        assert_eq!(labelled("Judg.0.0-Judg.21.25"), "Judges 1-21");
        assert_eq!(labelled("2Chr.13.22-2Chr.14.0"), "2 Chronicles 13:22");
    }

    #[test]
    fn marks_and_bad_parts_leave_the_rest_of_a_list() {
        let kjv = Versification::kjv();
        let at = VerseKey::new(kjv, "Gen", 16, 13).expect("a verse");
        let read = |words| label(&passage_of(None, words, kjv, &at).expect("read"));
        assert_eq!(read("Ps 69:34; *marg:"), "Psalms 69:34");
        assert_eq!(read("Ps 74:1; *title, marg:"), "Psalms 74:1");
        assert_eq!(
            read("38:26; Mt 27:24; *Gr:"),
            "Genesis 38:26; Matthew 27:24"
        );
        assert_eq!(
            read("32:30; 28:17:19; Jud 6:24"),
            "Genesis 32:30; Judges 6:24"
        );
        assert!(passage_of(None, "see above", kjv, &at).is_none());
    }

    #[test]
    fn a_lone_introduction_is_left_out() {
        let kjv = Versification::kjv();
        let mapped = Passage::parse(kjv, "Joel.2.0 Joel.3.1").expect("read");
        assert_eq!(without_lone_introductions(mapped).osis_ref(), "Joel.3.1");
    }

    #[test]
    fn a_long_verse_is_cut_between_words() {
        assert_eq!(start_of("In the beginning"), "In the beginning");
        let long = "word ".repeat(40);
        assert_eq!(
            start_of(long.trim_end()),
            format!("{}…", ["word"; 24].join(" "))
        );
    }

    #[test]
    fn a_list_is_cut_by_chapter() {
        let list = Passage::parse(Versification::kjv(), "Ps.33.6 Ps.33.9 Ps.148.5").expect("read");
        let parts: Vec<String> = by_chapter(&list).iter().map(label).collect();
        assert_eq!(parts, ["Psalms 33:6,9", "Psalms 148:5"]);
    }

    #[test]
    fn a_book_the_numbering_lacks_is_read_as_the_kjv() {
        let mt = Versification::by_name("MT").expect("known");
        let read = read_target(mt, "Matt.1.23").expect("read");
        assert_eq!(read.versification().name, "KJV");
        assert!(read_target(mt, "nowhere").is_none());
    }
}
