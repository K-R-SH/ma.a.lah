//! Parallel reading: one chapter in several versions, verses level across them.
//!
//! The first version is the base: its verses give the rows. For every other version each base
//! verse is mapped into that version's numbering with [`map_verse`], which gives nothing, one
//! verse or several. Base verses that share a verse of the other version are grouped, and the
//! group becomes one cell that spans their rows (the other version merges them) or holds several
//! verses (the other version splits one). Verses of the other version that no base verse reaches
//! get a row of their own, placed where they belong, so no text is dropped.
//!
//! The mapping code is the `jsword-rs` port, with its own golden tests; this file adds no
//! numbering rules.

use crate::count::count;
use std::collections::{BTreeMap, HashSet};

use jsword_rs::mapping::map_verse;
use jsword_rs::reference::VerseKey;
use jsword_rs::versification::Versification;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::compare::{self, Agreement, Difference};
use crate::error::{Error, ErrorCode, Result};
use crate::library::Library;
use crate::reading::MAX_VERSIONS;
use crate::reading::{check_place, name_of, no_such_book, read_err, Direction, Handle, Place};
use crate::study::matched;
use crate::view::{self, Block};

/// What one version shows in one row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Cell {
    /// The version has no verse here (it has no counterpart, or the pane cannot be shown).
    Empty,
    /// The cell above spans this row too.
    Covered,
    Text {
        /// The verse numbers the cell shows, in that version's numbering.
        verses: Vec<u32>,
        /// The OSIS id of the book the verses are in.
        book: String,
        /// The chapter of each verse, as numbered in that version: one for each of `verses`. A
        /// cell of a version that numbers differently can reach into the next chapter.
        chapters: Vec<u32>,
        /// Book, chapter and verses in that version's numbering (`John 3:16`, `Psalms 51:1-2`).
        reference: String,
        /// How many rows the cell covers, this one included.
        span: u32,
        blocks: Vec<Block>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ParallelRow {
    /// The base verse number (`3`), empty for a heading row or a row of extra verses.
    pub label: String,
    /// One cell for each pane, in the order of the panes.
    pub cells: Vec<Cell>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ParallelPane {
    pub module: String,
    /// The module's description (`King James Version`).
    pub description: String,
    pub direction: Direction,
    pub language: String,
    /// Why the pane cannot show the chapter (the version has no such book, or cannot be read).
    pub problem: Option<String>,
    /// The version has no text for this chapter, though it could be read.
    pub empty: bool,
}

/// A chapter in several versions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ParallelChapter {
    pub book: String,
    pub book_name: String,
    pub chapter: u32,
    /// `John 3`, in the base version.
    pub title: String,
    pub previous: Option<Place>,
    pub next: Option<Place>,
    pub panes: Vec<ParallelPane>,
    pub rows: Vec<ParallelRow>,
}

/// What one pane contributes: a cell for each base verse (index 0 is the chapter heading) and
/// the verses no base verse reaches, with the ordinal that says where they belong.
struct PaneCells {
    cells: Vec<Cell>,
    /// For each base verse, the ordinal (in this version) of the first verse its cell shows.
    anchors: Vec<Option<u32>>,
    extras: Vec<(u32, Cell)>,
}

impl PaneCells {
    fn empty(rows: usize) -> PaneCells {
        PaneCells {
            cells: vec![Cell::Empty; rows],
            anchors: vec![None; rows],
            extras: Vec::new(),
        }
    }
}

/// Names a run of verses of one versification: `John 3:16`, `John 3:16-17`, or both ends when
/// they are in different chapters.
fn reference_of(v11n: &Versification, ordinals: &[u32]) -> String {
    // Verse 0 is a title or a heading: it is named only when nothing else is shown, by the chapter.
    let numbered = |o: &&u32| v11n.decode_ordinal(**o).2 > 0;
    let (Some(&first), Some(&last)) = (
        ordinals.iter().find(numbered),
        ordinals.iter().rfind(numbered),
    ) else {
        return ordinals.first().map_or_else(String::new, |&o| {
            let (b, c, _) = v11n.decode_ordinal(o);
            format!("{} {c}", name_of(b))
        });
    };
    let (b, c, v) = v11n.decode_ordinal(first);
    let (lb, lc, lv) = v11n.decode_ordinal(last);
    let start = format!("{} {c}:{v}", name_of(b));
    if (b, c, v) == (lb, lc, lv) {
        start
    } else if (b, c) == (lb, lc) {
        format!("{start}-{lv}")
    } else if b == lb {
        format!("{start}–{lc}:{lv}")
    } else {
        format!("{start}–{} {lc}:{lv}", name_of(lb))
    }
}

/// The verse numbers a cell shows, its reference, and its text.
struct Shown {
    verses: Vec<u32>,
    book: String,
    chapters: Vec<u32>,
    reference: String,
    blocks: Vec<Block>,
}

impl Shown {
    fn into_cell(self, span: u32) -> Cell {
        Cell::Text {
            verses: self.verses,
            book: self.book,
            chapters: self.chapters,
            reference: self.reference,
            span,
            blocks: self.blocks,
        }
    }
}

/// The verse numbers, reference and blocks of some verses of a version, `None` when they hold no
/// text.
fn blocks_of(h: &Handle, ordinals: &[u32]) -> Result<Option<Shown>> {
    let v11n = h.v11n();
    let mut docs = Vec::new();
    let mut verses = Vec::new();
    for &o in ordinals {
        let verse = v11n.decode_ordinal(o).2;
        docs.push((
            verse,
            h.module
                .read_ordinal_doc(o)
                .map_err(|e| read_err(h.id(), e))?,
        ));
        verses.push(verse);
    }
    let mut blocks = view::build(&docs).blocks;
    matched::apply(h.id(), v11n, &mut blocks, &|verse| {
        ordinals
            .iter()
            .copied()
            .find(|&o| v11n.decode_ordinal(o).2 == verse)
    });
    let book = ordinals.first().map_or("", |&o| v11n.decode_ordinal(o).0);
    Ok((!blocks.is_empty()).then(|| Shown {
        verses,
        book: book.to_owned(),
        chapters: ordinals.iter().map(|&o| v11n.decode_ordinal(o).1).collect(),
        reference: reference_of(v11n, ordinals),
        blocks,
    }))
}

/// The base version's cells: one verse each.
#[expect(
    clippy::indexing_slicing,
    reason = "the cells are one for each verse up to the last"
)]
fn base_cells(h: &Handle, book: &str, chapter: u32) -> Result<PaneCells> {
    let v11n = h.v11n();
    let last = v11n.last_verse(book, chapter);
    let mut out = PaneCells::empty(last as usize + 1);
    for verse in 0..=last {
        let ordinal = v11n.ordinal(book, chapter, verse);
        out.anchors[verse as usize] = Some(ordinal);
        if let Some(shown) = blocks_of(h, &[ordinal])? {
            out.cells[verse as usize] = shown.into_cell(1);
        }
    }
    Ok(out)
}

/// Whether a verse of the other version belongs to another chapter of the base: it maps back
/// there and nowhere into the chapter being shown (Malachi 3:19 in Hebrew numbering is Malachi
/// 4:1 in the base). Such a verse is shown when that chapter is, not as an extra here.
fn belongs_elsewhere(
    vt: &'static Versification,
    vb: &'static Versification,
    (b, c, verse): (&str, u32, u32),
    (book, chapter): (&str, u32),
) -> bool {
    let back: Vec<VerseKey> = VerseKey::new(vt, b, c, verse)
        .and_then(|key| map_verse(&key, vb))
        .map(|p| p.verses().collect())
        .unwrap_or_default();
    !back.is_empty()
        && back
            .iter()
            .all(|k| k.book() != book || k.chapter() != chapter)
}

/// A run of base verses that share verses of the other version.
struct Group {
    start: usize,
    end: usize,
    ordinals: Vec<u32>,
}

/// Group the base verses that share a verse of the other version. `targets[i]` is what base verse
/// `i` maps to; a verse with nothing breaks a run, and a run keeps growing while the next verse
/// shares a verse with it, so a chain such as 1→{a}, 2→{a, b}, 3→{b} is one group.
fn groups(targets: &[Vec<u32>]) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    let mut open = false;
    for (verse, t) in targets.iter().enumerate() {
        if t.is_empty() {
            open = false;
            continue;
        }
        match out.last_mut() {
            Some(g) if open && t.iter().any(|o| g.ordinals.contains(o)) => {
                g.end = verse;
                g.ordinals.extend(t.iter().copied());
            }
            _ => {
                out.push(Group {
                    start: verse,
                    end: verse,
                    ordinals: t.clone(),
                });
                open = true;
            }
        }
    }
    out
}

/// The cells of a version other than the base.
#[expect(
    clippy::indexing_slicing,
    reason = "the groups are made from the rows the cells are made for"
)]
fn other_cells(base: &Handle, h: &Handle, book: &str, chapter: u32) -> Result<PaneCells> {
    let (vb, vt) = (base.v11n(), h.v11n());
    let rows = vb.last_verse(book, chapter) as usize + 1;
    // What each base verse maps to. A verse with no counterpart, or one the mapping cannot give
    // (JSword fails on a few), has nothing here; the verses it would have shown surface as extras.
    let targets: Vec<Vec<u32>> = (0..count(rows))
        .map(|verse| {
            VerseKey::new(vb, book, chapter, verse)
                .and_then(|key| map_verse(&key, vt))
                .map(|p| p.verses().map(|k| k.ordinal()).collect())
                .unwrap_or_default()
        })
        .collect();

    let mut out = PaneCells::empty(rows);
    let seen: HashSet<u32> = targets.iter().flatten().copied().collect();
    for g in groups(&targets) {
        let mut ordinals = g.ordinals;
        ordinals.sort_unstable();
        ordinals.dedup();
        let Some(shown) = blocks_of(h, &ordinals)? else {
            continue;
        };
        out.cells[g.start] = shown.into_cell(count(g.end - g.start + 1));
        for cell in &mut out.cells[g.start + 1..=g.end] {
            *cell = Cell::Covered;
        }
        out.anchors[g.start] = ordinals.first().copied();
    }

    // The chapters the verses came from; with none, the same chapter if the version has it.
    let mut chapters: Vec<(String, u32)> = Vec::new();
    for &o in &seen {
        let (b, c, _) = vt.decode_ordinal(o);
        if !chapters.iter().any(|(pb, pc)| pb == b && *pc == c) {
            chapters.push((b.to_owned(), c));
        }
    }
    if chapters.is_empty() && vt.contains_book(book) && chapter <= vt.last_chapter(book) {
        chapters.push((book.to_owned(), chapter));
    }
    chapters.sort();
    for (b, c) in chapters {
        for verse in 0..=vt.last_verse(&b, c) {
            let ordinal = vt.ordinal(&b, c, verse);
            if seen.contains(&ordinal) || belongs_elsewhere(vt, vb, (&b, c, verse), (book, chapter))
            {
                continue;
            }
            if let Some(shown) = blocks_of(h, &[ordinal])? {
                out.extras.push((ordinal, shown.into_cell(1)));
            }
        }
    }
    Ok(out)
}

/// Whether two language codes name the same language (`en`, `en-GB`).
fn same_language(a: &str, b: &str) -> bool {
    let primary = |code: &str| code.split('-').next().unwrap_or(code).to_ascii_lowercase();
    primary(a) == primary(b)
}

/// Mark in `other` how each cell differs from the verses of `first` it stands beside. A verse
/// with no counterpart is left alone. Strong's numbers count only if this chapter's agree.
fn mark_differences(first: &PaneCells, other: &mut PaneCells, english: bool) {
    let mut found = Vec::new();
    for (row, cell) in other.cells.iter().enumerate() {
        let Cell::Text { span, blocks, .. } = cell else {
            continue;
        };
        let beside = first
            .cells
            .iter()
            .skip(row)
            .take(*span as usize)
            .filter_map(|c| match c {
                Cell::Text { blocks, .. } => Some(blocks),
                _ => None,
            })
            .flatten();
        // Row 0 holds what stands before verse 1: with nothing there to compare, mark nothing.
        let beside = compare::read(beside);
        if row == 0 && beside.is_empty() {
            continue;
        }
        found.push((row, Difference::new(beside, compare::read(blocks), english)));
    }
    let mut agreement = Agreement::default();
    for (_, difference) in &found {
        difference.count(&mut agreement);
    }
    for (row, difference) in found {
        if let Some(Cell::Text { blocks, .. }) = other.cells.get_mut(row) {
            difference.mark(blocks, agreement.trusted());
        }
    }
}

/// A pane that cannot show the chapter: its cells are empty and it says why.
fn failed(h: Option<&Handle>, module: &str, problem: String) -> ParallelPane {
    ParallelPane {
        module: module.to_owned(),
        description: h.map_or_else(|| module.to_owned(), |h| h.description.clone()),
        direction: h.map_or(Direction::Ltr, Handle::direction),
        language: h.map_or_else(|| "en".to_owned(), Handle::language),
        problem: Some(problem),
        empty: false,
    }
}

impl Library {
    /// One chapter in one to [`MAX_VERSIONS`] versions. `place` is in the numbering of the first version,
    /// which gives the rows (see the module's description). A version other than the first that
    /// has no such book, or cannot be read, still gets a pane that says so; the rest show.
    /// With `differences`, each version in the first one's language is marked where its words
    /// differ from the first one's (see [`crate::view::Mark::Differs`]).
    pub fn parallel(
        &self,
        modules: &[String],
        book: &str,
        chapter: u32,
        differences: bool,
    ) -> Result<ParallelChapter> {
        if modules.is_empty() || modules.len() > MAX_VERSIONS {
            return Err(Error::new(
                ErrorCode::Module,
                format!("Choose from one to {MAX_VERSIONS} versions."),
            ));
        }
        let Some((first, others)) = modules.split_first() else {
            return Err(Error::new(ErrorCode::Module, "Choose a version."));
        };
        let base = self.handle(first)?;
        check_place(&base, book, chapter)?;

        let mut panes = vec![ParallelPane {
            module: base.id().to_owned(),
            description: base.description.clone(),
            direction: base.direction(),
            language: base.language(),
            problem: None,
            empty: false,
        }];
        let mut parts = vec![base_cells(&base, book, chapter)?];
        for id in others {
            let outcome = self.handle(id).and_then(|h| {
                if !h.v11n().contains_book(book) {
                    return Err(no_such_book(&h, book));
                }
                other_cells(&base, &h, book, chapter).map(|cells| (h, cells))
            });
            match outcome {
                Ok((h, cells)) => {
                    panes.push(ParallelPane {
                        module: h.id().to_owned(),
                        description: h.description.clone(),
                        direction: h.direction(),
                        language: h.language(),
                        problem: None,
                        empty: false,
                    });
                    parts.push(cells);
                }
                Err(e) => {
                    let h = self.handle(id).ok();
                    panes.push(failed(h.as_deref(), id, e.message));
                    let rows = parts.first().map_or(0, |p| p.cells.len());
                    parts.push(PaneCells::empty(rows));
                }
            }
        }

        if differences {
            if let Some((first, others)) = parts.split_first_mut() {
                let base = panes.first().map_or("", |p| p.language.as_str());
                for (pane, part) in panes.iter().skip(1).zip(others) {
                    if same_language(base, &pane.language) {
                        mark_differences(first, part, same_language(base, "en"));
                    }
                }
            }
        }
        let rows = assemble(&parts);
        for (pane, part) in panes.iter_mut().zip(&parts) {
            let shows = part.cells.iter().any(|c| matches!(c, Cell::Text { .. }))
                || !part.extras.is_empty();
            pane.empty = pane.problem.is_none() && !shows;
        }
        let (previous, next) = Self::neighbours(&base, book, chapter)?;
        Ok(ParallelChapter {
            book: book.to_owned(),
            book_name: name_of(book),
            chapter,
            title: format!("{} {chapter}", name_of(book)),
            previous,
            next,
            panes,
            rows,
        })
    }
}

/// Put the panes' cells into rows, with each pane's extra verses where they belong.
#[expect(
    clippy::indexing_slicing,
    reason = "every pane has the same rows, and row numbers stay below that count"
)]
fn assemble(parts: &[PaneCells]) -> Vec<ParallelRow> {
    let rows = parts[0].cells.len();
    // Where each extra verse goes: before the first row whose verse, in that pane's numbering,
    // comes after it; at the end if none does. Never inside a cell that spans rows.
    let mut before: BTreeMap<usize, Vec<(usize, &Cell)>> = BTreeMap::new();
    for (pane, part) in parts.iter().enumerate() {
        for (ordinal, cell) in &part.extras {
            let mut at = (0..rows)
                .find(|&i| part.anchors[i].is_some_and(|a| a > *ordinal))
                .unwrap_or(rows);
            while at > 0 && at < rows && parts.iter().any(|p| p.cells[at] == Cell::Covered) {
                at -= 1;
            }
            before.entry(at).or_default().push((pane, cell));
        }
    }
    let extra_rows = |at: usize, out: &mut Vec<ParallelRow>| {
        for (pane, cell) in before.get(&at).into_iter().flatten() {
            let mut cells = vec![Cell::Empty; parts.len()];
            cells[*pane] = (*cell).clone();
            out.push(ParallelRow {
                label: String::new(),
                cells,
            });
        }
    };
    let mut out = Vec::new();
    for i in 0..rows {
        extra_rows(i, &mut out);
        let cells: Vec<Cell> = parts.iter().map(|p| p.cells[i].clone()).collect();
        // Row 0 is the chapter heading: it is a row only when some version has one.
        if i == 0 && cells.iter().all(|c| *c == Cell::Empty) {
            continue;
        }
        out.push(ParallelRow {
            label: if i == 0 { String::new() } else { i.to_string() },
            cells,
        });
    }
    extra_rows(rows, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Inline, Mark};

    fn text(verses: &[u32], span: u32) -> Cell {
        Cell::Text {
            verses: verses.to_vec(),
            book: String::new(),
            chapters: vec![1; verses.len()],
            reference: String::new(),
            span,
            blocks: vec![Block::Paragraph { children: vec![] }],
        }
    }

    fn said(verses: &[u32], span: u32, text: &str) -> Cell {
        Cell::Text {
            verses: verses.to_vec(),
            book: String::new(),
            chapters: vec![1; verses.len()],
            reference: String::new(),
            span,
            blocks: jsword_blocks(text),
        }
    }

    fn jsword_blocks(text: &str) -> Vec<Block> {
        crate::view::build(&[(1, jsword_rs::osis::parse(text))]).blocks
    }

    /// The words a cell marks as added and as missing.
    fn marks_of(c: &Cell) -> String {
        let Cell::Text { blocks, .. } = c else {
            return String::new();
        };
        blocks
            .iter()
            .flat_map(|b| match b {
                Block::Paragraph { children } => children.as_slice(),
                _ => &[],
            })
            .filter_map(|i| match i {
                Inline::Text { text, marks } if marks.contains(&Mark::Differs) => {
                    Some(format!("+{text}"))
                }
                Inline::Removed { text } => Some(format!("-{text}")),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_merged_cell_is_compared_with_all_the_verses_it_covers() {
        let base = part(
            vec![
                Cell::Empty,
                said(&[1], 1, "one two"),
                said(&[2], 1, "three"),
            ],
            vec![],
            vec![],
        );
        let mut other = part(
            vec![
                Cell::Empty,
                said(&[1, 2], 2, "one two three"),
                Cell::Covered,
            ],
            vec![],
            vec![],
        );
        mark_differences(&base, &mut other, true);
        assert_eq!(marks_of(&other.cells[1]), "");
        // And a verse the base has whole, shown here as two verses in one cell.
        let base = part(
            vec![Cell::Empty, said(&[1], 1, "one two three")],
            vec![],
            vec![],
        );
        let mut other = part(
            vec![Cell::Empty, said(&[1, 2], 1, "one four three")],
            vec![],
            vec![],
        );
        mark_differences(&base, &mut other, true);
        assert_eq!(marks_of(&other.cells[1]), "-two+four");
    }

    #[test]
    fn verses_that_share_a_target_make_one_group() {
        // 1 and 2 map to the same verse (merged), 3 to a verse of its own, 4 to nothing,
        // 5 and 6 to two verses of which 6 shares one with 7 (a chain).
        let targets = vec![
            vec![],
            vec![10],
            vec![10],
            vec![11],
            vec![],
            vec![12, 13],
            vec![13],
            vec![14],
        ];
        let spans: Vec<(usize, usize)> =
            groups(&targets).iter().map(|g| (g.start, g.end)).collect();
        assert_eq!(spans, vec![(1, 2), (3, 3), (5, 6), (7, 7)]);
    }

    #[test]
    fn a_split_verse_is_one_group_with_two_targets() {
        let g = groups(&[vec![20, 21]]);
        assert_eq!((g[0].start, g[0].end), (0, 0));
        assert_eq!(g[0].ordinals, vec![20, 21]);
    }

    #[test]
    fn a_gap_ends_a_run_even_when_the_same_verse_comes_back() {
        let g = groups(&[vec![5], vec![], vec![5]]);
        assert_eq!(g.len(), 2);
    }

    fn part(cells: Vec<Cell>, anchors: Vec<Option<u32>>, extras: Vec<(u32, Cell)>) -> PaneCells {
        PaneCells {
            cells,
            anchors,
            extras,
        }
    }

    #[test]
    fn an_extra_verse_goes_before_the_row_that_comes_after_it() {
        let base = part(
            vec![Cell::Empty, text(&[1], 1), text(&[2], 1)],
            vec![Some(100), Some(101), Some(102)],
            vec![],
        );
        // The other version has a verse between what rows 1 and 2 show.
        let other = part(
            vec![Cell::Empty, text(&[1], 1), text(&[3], 1)],
            vec![None, Some(201), Some(203)],
            vec![(202, text(&[2], 1))],
        );
        let rows = assemble(&[base, other]);
        let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, vec!["1", "", "2"]);
        assert_eq!(rows[1].cells[0], Cell::Empty);
        assert_eq!(rows[1].cells[1], text(&[2], 1));
    }

    #[test]
    fn an_extra_verse_is_never_put_inside_a_spanning_cell() {
        let base = part(
            vec![Cell::Empty, text(&[1], 1), text(&[2], 1)],
            vec![Some(100), Some(101), Some(102)],
            vec![],
        );
        // One verse of the other version spans rows 1 and 2; an extra anchored at row 2.
        let other = part(
            vec![Cell::Empty, text(&[1], 2), Cell::Covered],
            vec![None, Some(201), None],
            vec![(202, text(&[2], 1)), (150, text(&[9], 1))],
        );
        let rows = assemble(&[base, other]);
        // 150 comes before everything with an anchor, 202 would fall at the end.
        assert_eq!(rows.first().unwrap().label, "");
        assert_eq!(rows.first().unwrap().cells[1], text(&[9], 1));
        let covered = rows
            .iter()
            .position(|r| r.cells[1] == Cell::Covered)
            .unwrap();
        assert_eq!(rows[covered - 1].cells[1], text(&[1], 2));
    }

    #[test]
    fn a_heading_row_is_left_out_when_no_version_has_a_heading() {
        let base = part(
            vec![Cell::Empty, text(&[1], 1)],
            vec![Some(1), Some(2)],
            vec![],
        );
        let rows = assemble(&[base]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].label, "1");
    }
}
