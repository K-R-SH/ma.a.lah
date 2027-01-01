//! Differences between two versions of a verse, marked in the second one's own text.
//!
//! Words are compared, not characters, folded as search folds them ([`tokens`]), so case, accents,
//! Hebrew points and punctuation do not count. A word of the other version that the first one does
//! not have gets [`Mark::Differs`]; a word of the first that is missing is put back where it would
//! stand as [`Inline::Removed`]. STEP compares characters of lower-cased text and prints the result
//! in a column of its own; this keeps the text as the module has it.
//!
//! Strong's numbers **grade** the marks and do not decide them: an added word that shares a number
//! with a missing one is the same original word worded differently ([`Mark::Reworded`]), and that
//! missing word is not drawn. Some modules carry wrong numbers, so [`Agreement`] says whether the
//! words the two versions share also share their numbers, and the numbers are ignored when not.

use std::collections::{BTreeMap, HashSet};
use std::ops::Range;

use crate::search::tokens;
use crate::study::StrongsNumber;
use crate::view::{Block, Inline, Mark};

/// Numbers are trusted while at most this share of the words both versions have, and both tag,
/// carry no common number. Set from whole-Bible measurements against the KJV (see the change's
/// design): a sound module stays well under it chapter by chapter, a badly tagged one does not.
const MAX_CLASH_PERCENT: usize = 35;

/// The Greek article (G3588) and the Hebrew object marker (H853). Tagged spans often carry one
/// beside the word that matters, so sharing it says nothing unless a word has no other number.
const FILLERS: [(char, u32); 2] = [('G', 3588), ('H', 853)];

/// The largest word table one comparison may fill (4,000 words a side, 64 MB). Only a broken
/// module has a verse near it; a longer one is left unmarked.
const MAX_CELLS: usize = 16_000_000;

/// Words too common to hold two differences apart: one kept alone between them is marked with
/// them, so that a reworded phrase reads as one.
const SMALL_WORDS: [&str; 14] = [
    "the", "of", "and", "a", "to", "in", "that", "for", "is", "he", "his", "him", "it", "unto",
];

/// A word of a text being compared.
#[derive(Debug, Clone)]
struct Word {
    range: Range<usize>,
    folded: String,
    numbers: Vec<StrongsNumber>,
}

/// The compared text of some blocks, as one string, and its words.
#[derive(Debug, Default)]
pub(crate) struct Text {
    text: String,
    words: Vec<Word>,
}

/// Read the text of `blocks`: what the verse says, without headings that are not part of it,
/// notes, alternate readings and verse numbers.
pub(crate) fn read<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> Text {
    let mut text = String::new();
    let mut tagged: Vec<(Range<usize>, Vec<StrongsNumber>)> = Vec::new();
    for block in blocks {
        match block {
            Block::Heading {
                canonical: false, ..
            } => {}
            Block::Heading { children, .. } | Block::Paragraph { children } => {
                collect(children, &mut text, &mut tagged);
                text.push('\n');
            }
            Block::Lines { lines } => {
                for line in lines {
                    collect(&line.children, &mut text, &mut tagged);
                    text.push('\n');
                }
            }
        }
    }
    let words = tokens(&text)
        .into_iter()
        .map(|t| Word {
            // The last tagged word that starts at or before this one, if it reaches it.
            numbers: tagged
                .get(..tagged.partition_point(|(r, _)| r.start <= t.start))
                .and_then(<[_]>::last)
                .filter(|(r, _)| t.start < r.end)
                .map(|(_, n)| n.clone())
                .unwrap_or_default(),
            range: t.start..t.end,
            folded: t.folded.replace('’', "'"),
        })
        .collect();
    Text { text, words }
}

fn collect(
    inlines: &[Inline],
    text: &mut String,
    tagged: &mut Vec<(Range<usize>, Vec<StrongsNumber>)>,
) {
    for inline in inlines {
        match inline {
            Inline::Text { text: t, .. } => text.push_str(t),
            Inline::Break => text.push('\n'),
            Inline::Word {
                strongs, children, ..
            } => {
                let start = text.len();
                collect(children, text, tagged);
                let numbers: Vec<_> = strongs
                    .iter()
                    .filter_map(|s| StrongsNumber::parse(s))
                    .collect();
                if !numbers.is_empty() {
                    tagged.push((start..text.len(), numbers));
                }
            }
            Inline::Reference { children, .. } => collect(children, text, tagged),
            Inline::Verse { .. }
            | Inline::Note { .. }
            | Inline::Variant { .. }
            | Inline::Removed { .. } => {}
        }
    }
}

/// How the words of two texts pair up: `(first, other)` indexes, each side `None` for a word the
/// text does not have. A longest common subsequence; what is missing comes before what is added.
fn pair(first: &[Word], other: &[Word]) -> Vec<(Option<usize>, Option<usize>)> {
    let (n, m) = (first.len(), other.len());
    if n.saturating_mul(m) > MAX_CELLS {
        return Vec::new();
    }
    let width = m + 1;
    let mut len = vec![0u32; (n + 1) * width];
    let same = |i: usize, j: usize| matches!((first.get(i), other.get(j)), (Some(a), Some(b)) if a.folded == b.folded);
    // The common length from `(i, j)` to the two ends.
    let from =
        |len: &[u32], i: usize, j: usize| len.get(i * width + j).copied().unwrap_or_default();
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            let best = if same(i, j) {
                from(&len, i + 1, j + 1) + 1
            } else {
                from(&len, i + 1, j).max(from(&len, i, j + 1))
            };
            if let Some(cell) = len.get_mut(i * width + j) {
                *cell = best;
            }
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::with_capacity(n.max(m));
    while i < n || j < m {
        if same(i, j) {
            out.push((Some(i), Some(j)));
            i += 1;
            j += 1;
        } else if i < n && (j == m || from(&len, i + 1, j) >= from(&len, i, j + 1)) {
            out.push((Some(i), None));
            i += 1;
        } else {
            out.push((None, Some(j)));
            j += 1;
        }
    }
    out
}

/// One side of a pair: the word of the first version, or of the other.
type Side = fn(&(Option<usize>, Option<usize>)) -> Option<usize>;

/// Whether a sentence, a phrase set off by `;` or `:`, a line or a paragraph ends inside the
/// words `from..=to`.
fn ends_between(text: &Text, from: usize, to: usize) -> bool {
    let start = text.words.get(from).map_or(0, |w| w.range.end);
    let end = text.words.get(to).map_or(0, |w| w.range.start);
    text.text
        .get(start..end)
        .is_some_and(|t| t.contains(['.', ';', ':', '!', '?', '\n']))
}

/// Unpair a small word that is the only one kept between two differences, so that they read as
/// one, with what is missing before what is added. Not where a sentence or a line ends among
/// them: the struck words of the second would be drawn back in the first.
fn absorb_small_words(
    pairs: &[(Option<usize>, Option<usize>)],
    first: &Text,
    other: &Text,
) -> Vec<(Option<usize>, Option<usize>)> {
    let differs = |k: usize| matches!(pairs.get(k), Some((None, _) | (_, None)));
    // Whether the words of one side, over the pairs `before..=after`, stay in one phrase.
    let whole = |before: usize, after: usize, text: &Text, side: Side| {
        let mut words = pairs
            .get(before..=after.min(pairs.len().saturating_sub(1)))
            .into_iter()
            .flatten()
            .filter_map(side);
        match words.next() {
            Some(from) => !ends_between(text, from, words.next_back().unwrap_or(from)),
            None => true,
        }
    };
    // A struck word is drawn before the other version's next word, so a run that ends in one
    // reaches to the kept word after it: moved to the start of the run, it must not pass a stop.
    let drawn_before = |after: usize| match pairs.get(after) {
        Some((_, None)) => after + 1,
        _ => after,
    };
    let mut alone = vec![false; pairs.len()];
    // Where the run of differences and taken up words that reaches the pair `k` starts.
    let mut before = 0;
    for (k, pair) in pairs.iter().enumerate() {
        if differs(k) {
            continue;
        }
        let small = pair
            .0
            .and_then(|i| first.words.get(i))
            .is_some_and(|w| SMALL_WORDS.contains(&w.folded.as_str()));
        let after = (k + 1..pairs.len())
            .take_while(|&i| differs(i))
            .last()
            .unwrap_or(k);
        let take = small
            && pair.1.is_some()
            && k > 0
            && differs(k - 1)
            && differs(k + 1)
            && whole(before, after, first, |p| p.0)
            && whole(before, drawn_before(after), other, |p| p.1);
        match alone.get_mut(k) {
            Some(slot) if take => *slot = true,
            _ => before = k + 1,
        }
    }
    let mut out = Vec::with_capacity(pairs.len());
    // The run of differences being gathered, and whether a small word was taken into it.
    let (mut missing, mut added, mut taken) = (Vec::new(), Vec::new(), false);
    let mut run = Vec::new();
    for (k, (&(i, j), alone)) in pairs.iter().zip(alone).enumerate() {
        if alone {
            missing.push((i, None));
            added.push((None, j));
            run.extend([(i, None), (None, j)]);
            taken = true;
        } else if differs(k) {
            if j.is_none() {
                missing.push((i, j));
            } else {
                added.push((i, j));
            }
            run.push((i, j));
        } else {
            flush_run(&mut out, &mut run, &mut missing, &mut added, &mut taken);
            out.push((i, j));
        }
    }
    flush_run(&mut out, &mut run, &mut missing, &mut added, &mut taken);
    out
}

/// Add a run of differences: as it was, or sorted when a small word was taken into it.
fn flush_run<T>(
    out: &mut Vec<T>,
    run: &mut Vec<T>,
    missing: &mut Vec<T>,
    added: &mut Vec<T>,
    taken: &mut bool,
) {
    if *taken {
        out.append(missing);
        out.append(added);
        run.clear();
    } else {
        out.append(run);
        missing.clear();
        added.clear();
    }
    *taken = false;
}

fn share_a_number(a: &[StrongsNumber], b: &HashSet<(char, u32)>) -> bool {
    a.iter().any(|n| b.contains(&key(n)))
}

fn key(n: &StrongsNumber) -> (char, u32) {
    (n.language.letter(), n.number)
}

/// The numbers that say which original word this is.
fn telling(numbers: &[StrongsNumber]) -> HashSet<(char, u32)> {
    let all = numbers.iter().map(key);
    let kept: HashSet<_> = all.clone().filter(|k| !FILLERS.contains(k)).collect();
    if kept.is_empty() {
        all.collect()
    } else {
        kept
    }
}

/// Over the words two versions share and both tag: how many there are, and how many carry no
/// common number.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Agreement {
    shared: usize,
    clashing: usize,
}

impl Agreement {
    pub(crate) fn trusted(self) -> bool {
        self.clashing * 100 <= self.shared * MAX_CLASH_PERCENT
    }
}

/// A word of the first version that the other does not have, at its place in the pairs.
struct Missing {
    at: usize,
    word: usize,
    numbers: HashSet<(char, u32)>,
}

/// One verse (or merged verses) of the first version against the same verses of another.
pub(crate) struct Difference {
    first: Text,
    other: Text,
    /// The words as they pair up.
    pairs: Vec<(Option<usize>, Option<usize>)>,
    /// The pairs that are marked: in English, with lone small words taken into the differences.
    marked: Vec<(Option<usize>, Option<usize>)>,
}

impl Text {
    pub(crate) fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

impl Difference {
    pub(crate) fn new(first: Text, other: Text, english: bool) -> Difference {
        let pairs = pair(&first.words, &other.words);
        let marked = if english {
            absorb_small_words(&pairs, &first, &other)
        } else {
            pairs.clone()
        };
        Difference {
            first,
            other,
            pairs,
            marked,
        }
    }

    /// Add what this verse says about the numbers of the two versions.
    pub(crate) fn count(&self, into: &mut Agreement) {
        for &(i, j) in &self.pairs {
            let (Some(i), Some(j)) = (i, j) else { continue };
            let (Some(a), Some(b)) = (self.first.words.get(i), self.other.words.get(j)) else {
                continue;
            };
            let (a, b) = (&a.numbers, &b.numbers);
            if a.is_empty() || b.is_empty() {
                continue;
            }
            into.shared += 1;
            if !share_a_number(a, &b.iter().map(key).collect()) {
                into.clashing += 1;
            }
        }
    }

    /// The mark of each added word of the other version, and the missing words of the first that
    /// an added one says again. Each added word stands for one missing word at most, the nearest
    /// with its number.
    fn grade(&self, use_numbers: bool) -> (Vec<Option<Mark>>, HashSet<usize>) {
        let missing: Vec<Missing> = self
            .marked
            .iter()
            .enumerate()
            .filter_map(|(at, p)| match *p {
                (Some(word), None) => Some(Missing {
                    at,
                    word,
                    numbers: telling(&self.first.words.get(word)?.numbers),
                }),
                _ => None,
            })
            .collect();
        let mut marks: Vec<Option<Mark>> = vec![None; self.other.words.len()];
        let mut said = HashSet::new();
        for (at, p) in self.marked.iter().enumerate() {
            let (None, Some(j)) = *p else { continue };
            let (Some(word), Some(mark)) = (self.other.words.get(j), marks.get_mut(j)) else {
                continue;
            };
            let numbers = telling(&word.numbers);
            let mut same = missing
                .iter()
                .filter(|m| use_numbers && !m.numbers.is_disjoint(&numbers))
                .peekable();
            *mark = Some(if same.peek().is_some() {
                Mark::Reworded
            } else {
                Mark::Differs
            });
            let nearest = same
                .filter(|m| !said.contains(&m.word))
                .min_by_key(|m| m.at.abs_diff(at));
            if let Some(m) = nearest {
                said.insert(m.word);
            }
        }
        (marks, said)
    }

    /// Mark the other version's blocks (the ones `other` was read from).
    pub(crate) fn mark(&self, blocks: &mut [Block], use_numbers: bool) {
        let (first, other) = (&self.first.words, &self.other.words);
        let (marks, said) = self.grade(use_numbers);
        // Missing words, by the word of the other version they stand before.
        let mut removed: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
        let mut at = 0;
        for &(i, j) in &self.marked {
            if let Some(j) = j {
                at = j + 1;
            } else if let Some((i, word)) = i.and_then(|i| Some((i, first.get(i)?))) {
                if !said.contains(&i) {
                    let text = self.first.text.get(word.range.clone()).unwrap_or_default();
                    removed.entry(at).or_default().push(text);
                }
            }
        }
        if other.is_empty() {
            return;
        }
        let mut rewrite = Rewrite {
            words: other,
            marks,
            removed: removed.into_iter().map(|(k, v)| (k, v.join(" "))).collect(),
            at: 0,
            next: 0,
        };
        for block in blocks {
            match block {
                Block::Heading {
                    canonical: false, ..
                } => {}
                Block::Heading { children, .. } | Block::Paragraph { children } => {
                    rewrite.line(children);
                }
                Block::Lines { lines } => {
                    for line in lines {
                        rewrite.line(&mut line.children);
                    }
                }
            }
        }
    }
}

/// Walks the blocks in the order [`read`] did, cutting text at word edges.
struct Rewrite<'a> {
    words: &'a [Word],
    marks: Vec<Option<Mark>>,
    removed: BTreeMap<usize, String>,
    /// Bytes of [`Text::text`] passed.
    at: usize,
    /// The first word that has not ended.
    next: usize,
}

impl Rewrite<'_> {
    fn line(&mut self, inlines: &mut Vec<Inline>) {
        self.inlines(inlines);
        self.at += 1;
    }

    fn inlines(&mut self, inlines: &mut Vec<Inline>) {
        for inline in std::mem::take(inlines) {
            match inline {
                Inline::Text { text, marks } => self.text(&text, &marks, inlines),
                Inline::Break => {
                    self.at += 1;
                    inlines.push(Inline::Break);
                }
                Inline::Word {
                    strongs,
                    lemma,
                    morph,
                    matched,
                    grammar,
                    mut children,
                } => {
                    self.inlines(&mut children);
                    let after = lift(&mut children, inlines);
                    inlines.push(Inline::Word {
                        strongs,
                        lemma,
                        morph,
                        matched,
                        grammar,
                        children,
                    });
                    inlines.extend(after);
                }
                Inline::Reference {
                    target,
                    mut children,
                } => {
                    self.inlines(&mut children);
                    let after = lift(&mut children, inlines);
                    inlines.push(Inline::Reference { target, children });
                    inlines.extend(after);
                }
                other => inlines.push(other),
            }
        }
    }

    fn text(&mut self, text: &str, marks: &[Mark], out: &mut Vec<Inline>) {
        let (start, end) = (self.at, self.at + text.len());
        self.at = end;
        let mut done = start;
        let piece = |from: usize, to: usize, extra: Option<Mark>, out: &mut Vec<Inline>| {
            let part = text.get(from - start..to - start);
            if let Some(part) = part.filter(|p| !p.is_empty()) {
                let mut marks = marks.to_vec();
                marks.extend(extra);
                out.push(Inline::Text {
                    text: part.to_owned(),
                    marks,
                });
            }
        };
        while let Some(word) = self.words.get(self.next) {
            if word.range.start >= end {
                break;
            }
            let from = word.range.start.max(start);
            let to = word.range.end.min(end);
            piece(done, from, None, out);
            if word.range.start >= start {
                if let Some(text) = self.removed.remove(&self.next) {
                    out.push(Inline::Removed { text });
                    out.push(space(marks));
                }
            }
            piece(from, to, self.marks.get(self.next).copied().flatten(), out);
            done = to;
            if word.range.end > end {
                break;
            }
            self.next += 1;
            // What is missing after the last word of all.
            if self.next == self.words.len() {
                if let Some(text) = self.removed.remove(&self.next) {
                    out.push(space(marks));
                    out.push(Inline::Removed { text });
                }
            }
        }
        piece(done, end, None, out);
    }
}

fn space(marks: &[Mark]) -> Inline {
    Inline::Text {
        text: " ".to_owned(),
        marks: marks.to_vec(),
    }
}

/// A missing word is not part of the tagged word or link it stands beside: move one at the start
/// of `children` to `before`, and return one at its end.
fn lift(children: &mut Vec<Inline>, before: &mut Vec<Inline>) -> Vec<Inline> {
    if matches!(children.first(), Some(Inline::Removed { .. })) {
        before.extend(children.drain(..2.min(children.len())));
    }
    match children.last() {
        Some(Inline::Removed { .. }) => children.split_off(children.len().saturating_sub(2)),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use jsword_rs::osis::parse;

    use super::*;
    use crate::view::build;

    fn blocks(osis: &str) -> Vec<Block> {
        build(&[(1, parse(osis))]).blocks
    }

    /// `{+added}`, `{~reworded}`, `{-missing}`; `<w>…</w>` for a tagged word.
    fn show(inlines: &[Inline]) -> String {
        inlines
            .iter()
            .map(|i| match i {
                Inline::Text { text, marks } if marks.contains(&Mark::Differs) => {
                    format!("{{+{text}}}")
                }
                Inline::Text { text, marks } if marks.contains(&Mark::Reworded) => {
                    format!("{{~{text}}}")
                }
                Inline::Text { text, .. } => text.clone(),
                Inline::Removed { text } => format!("{{-{text}}}"),
                Inline::Word { children, .. } => format!("<w>{}</w>", show(children)),
                Inline::Reference { children, .. } => show(children),
                Inline::Break => "/".to_owned(),
                _ => String::new(),
            })
            .collect()
    }

    fn compare(first: &str, other: &str) -> String {
        compare_in(first, other, true)
    }

    fn compare_in(first: &str, other: &str, english: bool) -> String {
        let first = blocks(first);
        let mut other = blocks(other);
        let difference = Difference::new(read(&first), read(&other), english);
        let mut agreement = Agreement::default();
        difference.count(&mut agreement);
        difference.mark(&mut other, agreement.trusted());
        other
            .iter()
            .map(|b| match b {
                Block::Paragraph { children } | Block::Heading { children, .. } => show(children),
                Block::Lines { lines } => lines
                    .iter()
                    .map(|l| show(&l.children))
                    .collect::<Vec<_>>()
                    .join("|"),
            })
            .collect::<Vec<_>>()
            .join("¶")
    }

    #[test]
    fn added_and_missing_words() {
        assert_eq!(
            compare("He saith unto him", "He said unto him"),
            "He {-saith} {+said} unto him"
        );
        assert_eq!(compare("one three", "one two three"), "one {+two} three");
        assert_eq!(compare("one two three", "one three"), "one {-two} three");
        assert_eq!(compare("one two.", "one."), "one {-two}.");
        assert_eq!(compare("Oh one two", "one two"), "{-Oh} one two");
        assert_eq!(compare("one and two", "one"), "one {-and two}");
    }

    #[test]
    fn a_small_word_alone_between_differences_is_part_of_them() {
        assert_eq!(
            compare("upon the face of the deep", "over the surface of the deep"),
            "{-upon the face} {+over} {+the} {+surface} of the deep"
        );
        // A longer word, or two small words, still hold the differences apart.
        assert_eq!(
            compare("upon earth below", "over earth beneath"),
            "{-upon} {+over} earth {-below} {+beneath}"
        );
        assert_eq!(
            compare("upon of the face", "over of the surface"),
            "{-upon} {+over} of the {-face} {+surface}"
        );
    }

    #[test]
    fn a_moved_word_is_missing_in_one_place_and_added_in_the_other() {
        assert_eq!(
            compare("now go quickly", "go quickly now"),
            "{-now} go quickly {+now}"
        );
    }

    #[test]
    fn case_accents_points_punctuation_and_apostrophes_do_not_count() {
        assert_eq!(
            compare(
                "The LORD, said: Balaam’s ass",
                "the Lord said Balaam's ass!"
            ),
            "the Lord said Balaam's ass!"
        );
        assert_eq!(compare("λόγος", "ΛΟΓΟΣ"), "ΛΟΓΟΣ");
        assert_eq!(compare("בְּרֵאשִׁית", "בראשית"), "בראשית");
    }

    #[test]
    fn text_without_spaces_is_compared_character_by_character() {
        assert_eq!(compare("神爱世人", "神愛世人"), "神{-爱} {+愛}世人");
    }

    #[test]
    fn headings_and_notes_are_not_compared() {
        assert_eq!(
            compare(
                "<title>One heading</title>In the <note>a note</note>beginning",
                "<title>Another</title>In the beginning"
            ),
            "Another¶In the beginning"
        );
    }

    #[test]
    fn marks_keep_red_letters_and_cross_a_line_or_a_tagged_word() {
        let out = compare(
            "Verily I say",
            r#"<q who="Jesus"><lg><l>Truly I</l><l>say</l></lg></q>"#,
        );
        assert_eq!(out, "{-Verily} {+Truly} I|say");
        // The missing word stands before the tagged one, not inside it.
        assert_eq!(
            compare("a big dog", r#"a <w lemma="strong:G2965">dog</w>"#),
            "a {-big} <w>dog</w>"
        );
        assert_eq!(
            compare("a dog ran", r#"a <w lemma="strong:G2965">dog</w>"#),
            "a <w>dog</w> {-ran}"
        );
        // A word whose letters are in two pieces is marked in both.
        assert_eq!(
            compare("the lord", r#"the <hi type="bold">LOR</hi>DS"#),
            "the {-lord} {+LOR}{+DS}"
        );
    }

    #[test]
    fn a_word_with_the_same_number_is_only_reworded() {
        assert_eq!(
            compare(
                r#"have <w lemma="strong:G166">everlasting</w> life"#,
                r#"have <w lemma="strong:G166">eternal</w> life"#
            ),
            "have <w>{~eternal}</w> life"
        );
        // A different number, and no number, keep the full marks.
        assert_eq!(
            compare(
                r#"<w lemma="strong:G1">old</w> man"#,
                r#"<w lemma="strong:G2">new</w> man"#
            ),
            "{-old} <w>{+new}</w> man"
        );
        assert_eq!(compare("old man", "new man"), "{-old} {+new} man");
    }

    #[test]
    fn numbers_are_ignored_when_shared_words_disagree() {
        let first = r#"<w lemma="strong:G1">for</w> <w lemma="strong:G3779">so</w> <w lemma="strong:G166">everlasting</w>"#;
        let other = r#"<w lemma="strong:G1">for</w> <w lemma="strong:G2443">so</w> <w lemma="strong:G166">eternal</w>"#;
        assert_eq!(
            compare(first, other),
            "<w>for</w> <w>so</w> {-everlasting} <w>{+eternal}</w>"
        );
    }

    #[test]
    fn a_missing_word_is_not_hidden_by_a_reworded_article() {
        assert_eq!(
            compare(
                r#"<w lemma="strong:G3588">that</w> man saw <w lemma="strong:G3588 strong:G935">King</w> David"#,
                r#"<w lemma="strong:G3588">the</w> man saw David"#,
            ),
            "<w>{~the}</w> man saw {-King} David"
        );
    }

    #[test]
    fn a_reworded_word_hides_one_missing_word_only() {
        assert_eq!(
            compare(
                r#"<w lemma="strong:G25">love</w> him and <w lemma="strong:G25">love</w> her"#,
                r#"<w lemma="strong:G25">like</w> him and her"#,
            ),
            "<w>{~like}</w> him and {-love} her"
        );
    }

    #[test]
    fn a_verse_too_long_to_compare_is_left_unmarked() {
        let (first, other) = ("word ".repeat(4_001), "term ".repeat(4_000));
        let out = compare(&first, &other);
        assert!(!out.contains('{'), "nothing is marked");
        assert_eq!(out.split_whitespace().count(), 4_000);
    }

    #[test]
    fn agreement_is_a_share_of_the_words_both_tag() {
        let a = |shared, clashing| Agreement { shared, clashing }.trusted();
        assert!(a(0, 0));
        assert!(a(20, 7));
        assert!(!a(20, 8));
    }

    /// PR 190: the words both versions have still say whether their numbers can be trusted.
    #[test]
    fn pr190_unpairing_a_small_word_does_not_make_bad_numbers_trusted() {
        // Shared words: "the" (numbers clash) and "dog" (numbers agree): 50%, over the 35% limit.
        let first = r#"<w lemma="strong:G10">old</w> <w lemma="strong:G1">the</w> <w lemma="strong:G11">big</w> <w lemma="strong:G5">dog</w> <w lemma="strong:G166">everlasting</w>"#;
        let other = r#"<w lemma="strong:G20">young</w> <w lemma="strong:G2">the</w> <w lemma="strong:G21">small</w> <w lemma="strong:G5">dog</w> <w lemma="strong:G166">eternal</w>"#;
        let out = compare(first, other);
        assert!(out.contains("{+eternal}"), "numbers were trusted: {out}");
    }

    /// PR 190, from BSB beside KJV, Genesis 1:8: what is struck stays near where it stood.
    #[test]
    fn pr190_struck_words_are_not_drawn_inside_an_earlier_phrase() {
        let out = compare(
            r#"God called the <w lemma="strong:H7549">firmament</w> <w lemma="strong:H8064">Heaven</w>. And the evening"#,
            r#"God called the <w lemma="strong:H7549">expanse</w> <w lemma="strong:H8064">sky</w>. And there was evening"#,
        );
        assert!(!out.contains("called the {-And the}"), "{out}");
    }

    /// PR 190, the same across a paragraph, with no numbers.
    #[test]
    fn pr190_struck_words_stay_in_their_paragraph() {
        let out = compare(
            "Sing now. The earth waits",
            "<p>Sing today.</p><p>The world waits</p>",
        );
        let first_paragraph = out.split('¶').next().unwrap_or_default();
        assert!(!first_paragraph.contains("earth"), "{out}");
    }

    /// PR 190 says other languages are unaffected. French "à" folds to "a".
    /// Shape of Genesis 4:3, `FreJND` beside `FreCrampon`.
    #[test]
    fn pr190_french_a_is_not_taken_for_the_english_word() {
        let out = compare_in("offrit à Yahweh", "apporta à l'Éternel", false);
        assert!(!out.contains("{+à}"), "the unchanged word is marked: {out}");
    }

    /// From BSB beside KJV, Leviticus 8:7: two small words in a row are taken in, and the
    /// sentence end between them is not seen.
    #[test]
    fn pr190_struck_words_stay_behind_a_sentence_end_between_two_small_words() {
        let out = compare(
            "put the ephod upon him, and he girded him",
            "put the ephod on him. He tied it",
        );
        let first_sentence = out.split('.').next().unwrap_or_default();
        assert!(!first_sentence.contains("girded"), "{out}");
    }

    /// BSB beside KJV, Leviticus 8:7, still: the "and" struck after the taken up word is
    /// drawn before it, on the other side of the other version's full stop.
    #[test]
    fn pr190_struck_word_after_the_last_small_word_stays_behind_the_sentence_end() {
        let out = compare(
            "put the ephod upon him, and he went",
            "put the ephod on him. He went",
        );
        let first_sentence = out.split('.').next().unwrap_or_default();
        assert!(!first_sentence.contains("and"), "{out}");
    }
}
