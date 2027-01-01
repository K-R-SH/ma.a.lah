//! The view tree: a chapter of OSIS verse trees turned into what a screen draws.
//!
//! `jsword-rs` returns one document tree per verse, and OSIS often starts a paragraph, a poetry
//! line or a quotation in one verse and ends it in another (`<l sID=".."/> ... <l eID=".."/>`).
//! So a chapter cannot be drawn verse by verse. [`build`] walks the verses in order as one stream,
//! keeps what is open between verses, and returns **blocks** (headings, paragraphs, groups of
//! poetry lines) made of **inline** nodes (text, words with their study data, verse numbers, notes).
//!
//! Rules:
//!
//! - **Nothing is dropped.** An element the model does not know contributes its text; the only
//!   things left out are empty words (`<w .../>` that mark where a Greek word has no English) and
//!   whitespace between blocks.
//! - **The module decides the structure.** Poetry lines appear where the module marks them and
//!   text flows where it does not. Nothing here invents a line break.
//! - **Verse numbers** are added by the chapter, not read from the markup: the number goes where
//!   the verse's text starts, after the headings and the block openings that the module places
//!   before the verse (`x-preverse` milestones).
//! - **Marks, not nesting, for style.** Words of Jesus, italics and the like are a list of
//!   [`Mark`]s on each piece of text, so a quotation can cross paragraphs without broken nesting.
//! - Notes are numbered through the chapter and carry their own text.

use crate::count::count;
use jsword_rs::osis::{Document, Node};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::study::{grammar, Grammar, Matched};

/// How a piece of text is set apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    /// Words of Jesus (`<q who="Jesus">`).
    Jesus,
    Italic,
    Bold,
    SmallCaps,
    /// The divine name (`<divineName>`), set in small capitals.
    DivineName,
    /// Words the translators added (`<transChange>`), set in italics.
    Added,
    Sup,
    Sub,
    /// A word the first version of a comparison does not have.
    Differs,
    /// The same original word as a missing one (they share a Strong's number), worded differently.
    Reworded,
}

/// One piece of a line of text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Inline {
    Text {
        text: String,
        marks: Vec<Mark>,
    },
    /// A line break inside running text: `<lb/>`, or a new line in a plain-text verse.
    Break,
    /// A word with study data. Strong's numbers are written without a prefix (`H430`); lemma and
    /// morphology tokens as the module has them.
    Word {
        strongs: Vec<String>,
        lemma: Vec<String>,
        morph: Vec<String>,
        /// What the Hebrew or Greek text says of a word that has no code of its own; its codes
        /// are in `morph` too.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<Matched>>")]
        matched: Vec<Matched>,
        /// What the codes say the word is, for the line below it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        grammar: Option<Grammar>,
        children: Vec<Inline>,
    },
    /// The number of the verse that starts here.
    Verse {
        number: u32,
    },
    /// Words of the first version of a comparison that this one does not have, where they would
    /// stand. Not part of this version's text.
    Removed {
        text: String,
    },
    /// A note. `number` counts from 1 through the chapter and `label` is `a`, `b`, … `z`, `aa`, ….
    Note {
        number: u32,
        label: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        kind: Option<String>,
        children: Vec<Inline>,
    },
    /// A cross-reference link, usually inside a note.
    Reference {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        target: Option<String>,
        children: Vec<Inline>,
    },
    /// An alternate reading. Kept in the tree; the Reader does not show it yet.
    Variant {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        kind: Option<String>,
        children: Vec<Inline>,
    },
}

/// A poetry line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Line {
    /// 1 is the first level of indentation.
    pub indent: u8,
    pub children: Vec<Inline>,
}

/// A block of the chapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    Heading {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        level: Option<u8>,
        /// The OSIS `type`: `psalm`, `parallel`, `x-h` and so on.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        kind: Option<String>,
        /// The heading is part of the verse text (a psalm title in Hebrew numbering).
        canonical: bool,
        children: Vec<Inline>,
    },
    Paragraph {
        children: Vec<Inline>,
    },
    Lines {
        lines: Vec<Line>,
    },
}

/// The result of [`build`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    pub blocks: Vec<Block>,
    /// How many repairs the parser made in the verses.
    pub warnings: u32,
}

/// Build the blocks of a chapter. `verses` is `(number, document)` in order; number 0 is the
/// chapter heading, which gets no verse number.
#[must_use]
pub fn build(verses: &[(u32, Document)]) -> Built {
    let mut b = Builder::default();
    for (n, doc) in verses {
        b.pending_verse = (*n > 0).then_some(*n);
        b.warnings += count(doc.warnings.len());
        for node in &doc.nodes {
            b.node(node);
        }
    }
    b.finish()
}

/// Whether the blocks hold at least one verse number, i.e. the module had text for the chapter.
#[must_use]
pub fn has_verses(blocks: &[Block]) -> bool {
    blocks.iter().any(|b| match b {
        Block::Paragraph { children } => children.iter().any(is_verse),
        Block::Lines { lines } => lines.iter().any(|l| l.children.iter().any(is_verse)),
        Block::Heading { .. } => false,
    })
}

fn is_verse(i: &Inline) -> bool {
    matches!(i, Inline::Verse { .. })
}

enum Cur {
    Para(Vec<Inline>),
    Line { indent: u8, inl: Vec<Inline> },
}

#[derive(Default)]
struct Builder {
    blocks: Vec<Block>,
    /// Lines of the poetry group being built.
    lines: Vec<Line>,
    /// Inside `<lg>`: text outside a paragraph goes into a line.
    in_lg: bool,
    cur: Option<Cur>,
    /// One entry per open quotation; `Some(Jesus)` for the words of Jesus.
    quotes: Vec<Option<Mark>>,
    pending_verse: Option<u32>,
    /// Depth of `x-preverse` milestones: what comes before the verse number.
    preverse: u32,
    notes: u32,
    warnings: u32,
}

impl Builder {
    fn finish(mut self) -> Built {
        self.end_cur();
        self.end_lines();
        Built {
            blocks: self.blocks,
            warnings: self.warnings,
        }
    }

    fn marks(&self) -> Vec<Mark> {
        let mut m: Vec<Mark> = self.quotes.iter().flatten().copied().collect();
        m.dedup();
        m
    }

    // ------------------------------------------------------------------ blocks

    fn end_cur(&mut self) {
        match self.cur.take() {
            Some(Cur::Para(inl)) => {
                let inl = tidy(inl);
                if !inl.is_empty() {
                    self.blocks.push(Block::Paragraph { children: inl });
                }
            }
            Some(Cur::Line { indent, inl }) => {
                let inl = tidy(inl);
                if !inl.is_empty() {
                    self.lines.push(Line {
                        indent,
                        children: inl,
                    });
                }
            }
            None => {}
        }
    }

    fn end_lines(&mut self) {
        self.end_cur();
        if !self.lines.is_empty() {
            let lines = std::mem::take(&mut self.lines);
            self.blocks.push(Block::Lines { lines });
        }
        self.in_lg = false;
    }

    fn begin_para(&mut self) {
        self.end_lines();
        self.cur = Some(Cur::Para(Vec::new()));
    }

    fn end_para(&mut self) {
        if matches!(self.cur, Some(Cur::Para(_))) {
            self.end_cur();
        }
    }

    fn begin_lines(&mut self) {
        self.end_cur();
        self.in_lg = true;
    }

    fn begin_line(&mut self, indent: Option<u32>) {
        self.end_cur();
        self.in_lg = true;
        let indent = indent.unwrap_or(1).clamp(1, 9) as u8;
        self.cur = Some(Cur::Line {
            indent,
            inl: Vec::new(),
        });
    }

    fn end_line(&mut self) {
        if matches!(self.cur, Some(Cur::Line { .. })) {
            self.end_cur();
        }
    }

    fn heading(&mut self, h: Block) {
        self.end_lines();
        self.blocks.push(h);
    }

    fn open_implicit(&mut self) {
        if self.in_lg {
            self.begin_line(None);
        } else {
            self.begin_para();
        }
    }

    #[expect(clippy::expect_used, reason = "every caller opens a block first")]
    fn target(&mut self) -> &mut Vec<Inline> {
        match self.cur.as_mut().expect("a block is open") {
            Cur::Para(v) => v,
            Cur::Line { inl, .. } => inl,
        }
    }

    fn flush_verse(&mut self) {
        if let Some(n) = self.pending_verse.take() {
            if self.cur.is_none() {
                self.open_implicit();
            }
            self.target().push(Inline::Verse { number: n });
        }
    }

    /// Add an inline piece to the open block, opening one if needed.
    fn leaf(&mut self, inline: Inline) {
        let blank = is_blank(&inline);
        if self.cur.is_none() {
            if blank {
                return;
            }
            self.open_implicit();
        }
        if !blank {
            self.flush_verse();
        }
        self.target().push(inline);
    }

    // ------------------------------------------------------------------ nodes

    fn inline(&mut self, node: &Node) {
        let mut out = Vec::new();
        let mut marks = self.marks();
        inline(node, &mut marks, &mut self.notes, &mut out);
        for i in out {
            self.leaf(i);
        }
    }

    fn children(&mut self, nodes: &[Node]) {
        for n in nodes {
            self.node(n);
        }
    }

    fn node(&mut self, node: &Node) {
        match node {
            Node::Text { text } => {
                let marks = self.marks();
                self.leaf(Inline::Text {
                    text: text.clone(),
                    marks,
                });
            }
            Node::Word(_) | Node::Note(_) | Node::Reference(_) | Node::Variant(_) => {
                self.inline(node);
            }
            Node::Emphasis(_) | Node::Transchange(_) | Node::DivineName(_) => self.inline(node),
            // The chapter adds verse numbers itself, so verse markers only carry their children.
            Node::Verse(v) => self.children(&v.children),
            Node::Division(d) => self.division(d),
            Node::Paragraph(b) => {
                if b.sid.is_some() {
                    self.begin_para();
                } else if b.eid.is_some() {
                    self.end_para();
                } else if b.children.is_empty() {
                    // `<p/>`: a paragraph break.
                    self.begin_para();
                } else {
                    self.begin_para();
                    self.children(&b.children);
                    self.end_para();
                }
            }
            Node::LineGroup(b) => {
                if b.sid.is_some() {
                    self.begin_lines();
                } else if b.eid.is_some() {
                    self.end_lines();
                } else {
                    self.begin_lines();
                    self.children(&b.children);
                    self.end_lines();
                }
            }
            Node::Line(l) => {
                if l.sid.is_some() {
                    self.begin_line(l.indent);
                } else if l.eid.is_some() {
                    self.end_line();
                } else if !l.children.is_empty() {
                    self.begin_line(l.indent);
                    self.children(&l.children);
                    self.end_line();
                }
            }
            Node::Heading(h) => {
                let mut notes = self.notes;
                let children = inline_children(&h.children, &mut Vec::new(), &mut notes);
                self.notes = notes;
                let canonical = h.attrs.iter().any(|(k, v)| k == "canonical" && v == "true");
                self.heading(Block::Heading {
                    level: h.level.map(|l| l.min(9) as u8),
                    kind: h.kind.clone(),
                    canonical,
                    children: tidy(children),
                });
            }
            Node::Quote(q) => {
                let mark = q
                    .who
                    .as_deref()
                    .is_some_and(|w| w.eq_ignore_ascii_case("jesus"))
                    .then_some(Mark::Jesus);
                if q.sid.is_some() {
                    self.quotes.push(mark);
                } else if q.eid.is_some() {
                    self.quotes.pop();
                } else {
                    self.quotes.push(mark);
                    self.children(&q.children);
                    self.quotes.pop();
                }
            }
            Node::Item(p) => {
                self.begin_para();
                self.children(&p.children);
                self.end_para();
            }
            Node::Table(p) | Node::Row(p) | Node::Cell(p) | Node::List(p) => {
                self.children(&p.children);
            }
            // Dictionary entries are not part of a chapter; if one turns up, show its text.
            Node::Entry(p) | Node::Def(p) => self.children(&p.children),
            Node::Orth(o) => self.children(&o.children),
            Node::Pron(o) => self.children(&o.children),
            Node::Unknown(u) => {
                if u.tag == "lb" {
                    match attr(&u.attrs, "type") {
                        Some("x-begin-paragraph") => self.begin_para(),
                        Some("x-end-paragraph") => self.end_para(),
                        _ => self.leaf(line_break(&u.attrs, self.marks())),
                    }
                } else {
                    self.children(&u.children);
                }
            }
        }
    }

    fn division(&mut self, d: &jsword_rs::osis::Division) {
        if attr(&d.attrs, "subType") == Some("x-preverse") {
            if d.sid.is_some() {
                self.preverse += 1;
            } else if d.eid.is_some() {
                self.preverse = self.preverse.saturating_sub(1);
                if self.preverse == 0 && self.pending_verse.is_some() {
                    if self.cur.is_none() {
                        self.open_implicit();
                    }
                    self.flush_verse();
                }
            }
            return;
        }
        let paragraph = matches!(d.kind.as_deref(), Some("x-p" | "paragraph"));
        if d.sid.is_some() {
            if paragraph {
                self.begin_para();
            }
        } else if d.eid.is_some() {
            if paragraph {
                self.end_para();
            }
        } else if paragraph {
            self.begin_para();
            self.children(&d.children);
            self.end_para();
        } else {
            self.children(&d.children);
        }
    }
}

fn attr<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// An `<lb/>` as an inline piece. An optional break is only a place where a line may wrap, so it
/// stays a space.
fn line_break(attrs: &[(String, String)], marks: Vec<Mark>) -> Inline {
    if attr(attrs, "type") == Some("x-optional") {
        Inline::Text {
            text: " ".to_owned(),
            marks,
        }
    } else {
        Inline::Break
    }
}

/// White space or a line break: nothing that opens a block or takes a verse number.
fn is_blank(inline: &Inline) -> bool {
    match inline {
        Inline::Text { text, .. } => text.trim().is_empty(),
        Inline::Break => true,
        _ => false,
    }
}

/// `a` to `z`, then `aa`, `ab`, ….
fn label(number: u32) -> String {
    let mut n = number - 1;
    let mut s = Vec::new();
    loop {
        s.push(b'a' + (n % 26) as u8);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    s.reverse();
    s.into_iter().map(char::from).collect()
}

#[expect(
    clippy::similar_names,
    reason = "`nodes` go in and `notes` are counted"
)]
fn inline_children(nodes: &[Node], marks: &mut Vec<Mark>, notes: &mut u32) -> Vec<Inline> {
    let mut out = Vec::new();
    for n in nodes {
        inline(n, marks, notes, &mut out);
    }
    out
}

/// The nodes of an entry that is read as one run of text, such as a commentary's.
pub(crate) fn inline_of(nodes: &[Node]) -> Vec<Inline> {
    let mut counted = 0;
    tidy(inline_children(nodes, &mut Vec::new(), &mut counted))
}

#[expect(
    clippy::similar_names,
    reason = "`nodes` go in and `notes` are counted"
)]
fn with_mark(
    mark: Option<Mark>,
    nodes: &[Node],
    marks: &mut Vec<Mark>,
    notes: &mut u32,
    out: &mut Vec<Inline>,
) {
    let added = mark.filter(|m| !marks.contains(m));
    if let Some(m) = added {
        marks.push(m);
    }
    for n in nodes {
        inline(n, marks, notes, out);
    }
    if added.is_some() {
        marks.pop();
    }
}

/// A node as inline pieces, for the inside of words, notes and the like, where blocks make no sense.
fn inline(node: &Node, marks: &mut Vec<Mark>, notes: &mut u32, out: &mut Vec<Inline>) {
    match node {
        Node::Text { text } => out.push(Inline::Text {
            text: text.clone(),
            marks: marks.clone(),
        }),
        Node::Word(w) => {
            let children = inline_children(&w.children, marks, notes);
            if !children.is_empty() {
                out.push(Inline::Word {
                    strongs: w.strongs.clone(),
                    lemma: w.lemma.clone(),
                    morph: w.morph.clone(),
                    matched: Vec::new(),
                    grammar: grammar::of(&w.morph),
                    children,
                });
            }
        }
        Node::Note(n) => {
            *notes += 1;
            let number = *notes;
            let children = inline_children(&n.children, &mut Vec::new(), notes);
            out.push(Inline::Note {
                number,
                label: label(number),
                kind: n.kind.clone(),
                children,
            });
        }
        Node::Reference(r) => out.push(Inline::Reference {
            target: r.target.clone(),
            children: inline_children(&r.children, marks, notes),
        }),
        Node::Variant(v) => out.push(Inline::Variant {
            kind: v.kind.clone(),
            children: inline_children(&v.children, &mut Vec::new(), notes),
        }),
        Node::Quote(q) => {
            let jesus = q
                .who
                .as_deref()
                .is_some_and(|w| w.eq_ignore_ascii_case("jesus"))
                .then_some(Mark::Jesus);
            with_mark(jesus, &q.children, marks, notes, out);
        }
        Node::Emphasis(e) => {
            let mark = match e.style.as_deref() {
                Some("italic") => Some(Mark::Italic),
                Some("bold") => Some(Mark::Bold),
                Some("small-caps") => Some(Mark::SmallCaps),
                Some("super") => Some(Mark::Sup),
                Some("sub") => Some(Mark::Sub),
                _ => None,
            };
            with_mark(mark, &e.children, marks, notes, out);
        }
        Node::Transchange(t) => with_mark(Some(Mark::Added), &t.children, marks, notes, out),
        Node::DivineName(p) => with_mark(Some(Mark::DivineName), &p.children, marks, notes, out),
        Node::Heading(h) => with_mark(None, &h.children, marks, notes, out),
        Node::Paragraph(b) | Node::LineGroup(b) => with_mark(None, &b.children, marks, notes, out),
        Node::Line(l) => with_mark(None, &l.children, marks, notes, out),
        Node::Division(d) => with_mark(None, &d.children, marks, notes, out),
        Node::Verse(v) => with_mark(None, &v.children, marks, notes, out),
        Node::Table(p) | Node::Row(p) | Node::Cell(p) | Node::List(p) | Node::Item(p) => {
            with_mark(None, &p.children, marks, notes, out);
        }
        Node::Entry(p) | Node::Def(p) => with_mark(None, &p.children, marks, notes, out),
        Node::Orth(o) => with_mark(None, &o.children, marks, notes, out),
        Node::Pron(o) => with_mark(None, &o.children, marks, notes, out),
        Node::Unknown(u) if u.tag == "lb" => out.push(line_break(&u.attrs, marks.clone())),
        Node::Unknown(u) => with_mark(None, &u.children, marks, notes, out),
    }
}

/// Join neighbouring text with the same marks and trim the ends of the block.
fn tidy(inl: Vec<Inline>) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::with_capacity(inl.len());
    for i in inl {
        // One empty line at most.
        if i == Inline::Break {
            let breaks = out
                .iter()
                .rev()
                .take_while(|p| is_blank(p))
                .filter(|p| **p == Inline::Break)
                .count();
            if breaks >= 2 {
                continue;
            }
        }
        if let (
            Some(Inline::Text {
                text: prev,
                marks: pm,
            }),
            Inline::Text { text, marks },
        ) = (out.last_mut(), &i)
        {
            if pm == marks {
                prev.push_str(text);
                continue;
            }
        }
        out.push(i);
    }
    // Leading space, and the space before a verse number that starts a block, is not wanted.
    while out.first().is_some_and(is_blank) {
        out.remove(0);
    }
    if let Some(Inline::Text { text, .. }) = out.first_mut() {
        *text = text.trim_start().to_owned();
    }
    while out.last().is_some_and(is_blank) {
        out.pop();
    }
    if let Some(Inline::Text { text, .. }) = out.last_mut() {
        *text = text.trim_end().to_owned();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsword_rs::osis::parse;

    fn chapter(verses: &[(u32, &str)]) -> Built {
        let docs: Vec<(u32, Document)> = verses.iter().map(|(n, t)| (*n, parse(t))).collect();
        build(&docs)
    }

    fn text_of(inl: &[Inline]) -> String {
        inl.iter()
            .map(|i| match i {
                Inline::Text { text, .. } => text.clone(),
                Inline::Word { children, .. } => text_of(children),
                Inline::Verse { number } => format!("[{number}]"),
                Inline::Break => "\n".to_owned(),
                Inline::Removed { text } => format!("-{text}-"),
                Inline::Note { label, .. } => format!("<{label}>"),
                Inline::Reference { children, .. } | Inline::Variant { children, .. } => {
                    text_of(children)
                }
            })
            .collect()
    }

    fn para(b: &Block) -> String {
        match b {
            Block::Paragraph { children } => text_of(children),
            other => panic!("not a paragraph: {other:?}"),
        }
    }

    #[test]
    fn a_line_break_is_kept_and_takes_no_verse_number() {
        let docs: Vec<(u32, Document)> = [
            (1, "A HEADING\nIn the beginning.\n\n\n\nNEXT"),
            (2, "\nAnd the earth.\n"),
        ]
        .iter()
        .map(|(n, t)| (*n, jsword_rs::osis::plain_text_document(t)))
        .collect();
        let b = build(&docs);
        assert_eq!(
            para(&b.blocks[0]),
            "[1]A HEADING\nIn the beginning.\n\nNEXT\n[2]And the earth."
        );
    }

    #[test]
    fn an_optional_line_break_is_a_space() {
        let b = chapter(&[(1, r#"one<lb type="x-optional"/>two"#)]);
        assert_eq!(para(&b.blocks[0]), "[1]one two");
    }

    #[test]
    fn plain_verses_make_one_paragraph_with_numbers() {
        let b = chapter(&[(1, "In the beginning. "), (2, "And the earth.")]);
        assert_eq!(b.blocks.len(), 1);
        assert_eq!(para(&b.blocks[0]), "[1]In the beginning. [2]And the earth.");
    }

    #[test]
    fn a_line_break_is_kept() {
        let doc = jsword_rs::osis::plain_text_document("In the\nbeginning");
        let b = build(&[(1, doc)]);
        assert_eq!(para(&b.blocks[0]), "[1]In the\nbeginning");
    }

    #[test]
    fn a_line_break_inside_other_markup_is_kept() {
        let b = chapter(&[(1, r#"<hi type="italic">In the<lb/>beginning</hi>"#)]);
        assert_eq!(para(&b.blocks[0]), "[1]In the\nbeginning");
    }

    #[test]
    fn paragraph_milestones_cross_verses() {
        let b = chapter(&[
            (1, r#"<div sID="p1" type="x-p"/>One. "#),
            (2, r#"Two. <div eID="p1" type="x-p"/>"#),
            (
                3,
                r#"<div sID="p2" type="x-p"/>Three.<div eID="p2" type="x-p"/>"#,
            ),
        ]);
        assert_eq!(b.blocks.len(), 2);
        assert_eq!(para(&b.blocks[0]), "[1]One. [2]Two.");
        assert_eq!(para(&b.blocks[1]), "[3]Three.");
    }

    #[test]
    fn poetry_lines_are_kept_with_their_indent() {
        let b = chapter(&[
            (
                1,
                r#"<lg sID="g"/><l level="1" sID="a"/>The Lord is my shepherd;<l eID="a" level="1"/> <l level="2" sID="b"/>I shall not want.<l eID="b" level="2"/>"#,
            ),
            (
                2,
                r#"<l level="1" sID="c"/>He maketh me lie down<l eID="c" level="1"/><lg eID="g"/>"#,
            ),
        ]);
        assert_eq!(b.blocks.len(), 1);
        let Block::Lines { lines } = &b.blocks[0] else {
            panic!("not lines: {:?}", b.blocks)
        };
        let got: Vec<(u8, String)> = lines
            .iter()
            .map(|l| (l.indent, text_of(&l.children)))
            .collect();
        assert_eq!(
            got,
            vec![
                (1, "[1]The Lord is my shepherd;".to_owned()),
                (2, "I shall not want.".to_owned()),
                (1, "[2]He maketh me lie down".to_owned()),
            ]
        );
    }

    #[test]
    fn text_without_line_markup_flows() {
        let b = chapter(&[
            (1, "The Lord is my shepherd; "),
            (2, "He maketh me lie down."),
        ]);
        assert_eq!(b.blocks.len(), 1);
        assert_eq!(
            para(&b.blocks[0]),
            "[1]The Lord is my shepherd; [2]He maketh me lie down."
        );
    }

    #[test]
    fn preverse_content_comes_before_the_verse_number() {
        let b = chapter(&[(
            1,
            r#"<div type="x-milestone" subType="x-preverse" sID="pv"/><title canonical="true" type="psalm">A Psalm of David.</title> <lg sID="g"/> <l level="1" sID="a"/><div type="x-milestone" subType="x-preverse" eID="pv"/>The Lord is my shepherd.<l eID="a" level="1"/><lg eID="g"/>"#,
        )]);
        assert_eq!(b.blocks.len(), 2);
        match &b.blocks[0] {
            Block::Heading {
                kind,
                canonical,
                children,
                ..
            } => {
                assert_eq!(kind.as_deref(), Some("psalm"));
                assert!(*canonical);
                assert_eq!(text_of(children), "A Psalm of David.");
            }
            other => panic!("{other:?}"),
        }
        let Block::Lines { lines } = &b.blocks[1] else {
            panic!("{:?}", b.blocks)
        };
        assert_eq!(text_of(&lines[0].children), "[1]The Lord is my shepherd.");
    }

    #[test]
    fn a_heading_ends_the_paragraph() {
        let b = chapter(&[
            (0, "<title>Jesus and Nicodemus</title>"),
            (1, "Now there was a man. <title>Another</title>"),
            (2, "He came."),
        ]);
        assert_eq!(b.blocks.len(), 4);
        assert!(matches!(b.blocks[0], Block::Heading { .. }));
        assert_eq!(para(&b.blocks[1]), "[1]Now there was a man.");
        assert!(matches!(b.blocks[2], Block::Heading { .. }));
        assert_eq!(para(&b.blocks[3]), "[2]He came.");
    }

    #[test]
    fn words_of_jesus_cross_verses_and_paragraphs() {
        let b = chapter(&[
            (
                1,
                r#"He said, <q who="Jesus" sID="q1"/>Follow me. <div eID="p" type="x-p"/>"#,
            ),
            (
                2,
                r#"<div sID="p2" type="x-p"/>Come now.<q eID="q1" who="Jesus"/> They went."#,
            ),
        ]);
        let marks: Vec<(String, Vec<Mark>)> = b
            .blocks
            .iter()
            .flat_map(|bl| match bl {
                Block::Paragraph { children } => children.clone(),
                _ => vec![],
            })
            .filter_map(|i| match i {
                Inline::Text { text, marks } => Some((text, marks)),
                _ => None,
            })
            .collect();
        assert!(marks.contains(&("Follow me.".to_owned(), vec![Mark::Jesus])));
        assert!(marks.contains(&("Come now.".to_owned(), vec![Mark::Jesus])));
        assert!(marks.contains(&(" They went.".to_owned(), vec![])));
    }

    #[test]
    fn a_quotation_container_marks_its_words() {
        let b = chapter(&[(
            1,
            r#"He said, <q who="Jesus">Follow <hi type="italic">me</hi></q>."#,
        )]);
        let Block::Paragraph { children } = &b.blocks[0] else {
            panic!()
        };
        let italic = children.iter().any(|i| {
            matches!(i, Inline::Text { text, marks }
                if text == "me" && marks == &vec![Mark::Jesus, Mark::Italic])
        });
        assert!(italic, "{children:?}");
    }

    #[test]
    fn words_keep_study_data_and_empty_words_go() {
        let b = chapter(&[(
            1,
            r#"<w lemma="strong:H430 lemma.X:אלהים" morph="oshm:HNp">God</w><w lemma="strong:G846"/> said"#,
        )]);
        let Block::Paragraph { children } = &b.blocks[0] else {
            panic!()
        };
        assert_eq!(children.len(), 3);
        match &children[1] {
            Inline::Word {
                strongs,
                lemma,
                morph,
                matched: _,
                grammar: _,
                children,
            } => {
                assert_eq!(strongs, &["H430"]);
                assert_eq!(lemma, &["lemma.X:אלהים"]);
                assert_eq!(morph, &["oshm:HNp"]);
                assert_eq!(text_of(children), "God");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn notes_are_numbered_through_the_chapter_with_letters() {
        let mut verses = Vec::new();
        let mut owned = Vec::new();
        for n in 1..=28u32 {
            owned.push((n, format!(r#"w<note type="x-footnote">Note {n}</note>."#)));
        }
        for (n, t) in &owned {
            verses.push((*n, t.as_str()));
        }
        let b = chapter(&verses);
        let Block::Paragraph { children } = &b.blocks[0] else {
            panic!()
        };
        let labels: Vec<String> = children
            .iter()
            .filter_map(|i| match i {
                Inline::Note { label, .. } => Some(label.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(labels.len(), 28);
        assert_eq!(&labels[0], "a");
        assert_eq!(&labels[25], "z");
        assert_eq!(&labels[26], "aa");
        assert_eq!(&labels[27], "ab");
    }

    #[test]
    fn a_note_carries_its_text_and_cross_references() {
        let b = chapter(&[(
            1,
            r#"God<note type="crossReference"><reference osisRef="John.1.1">John 1:1</reference>; Heb 11:3</note>"#,
        )]);
        let Block::Paragraph { children } = &b.blocks[0] else {
            panic!()
        };
        let Inline::Note {
            kind, children: n, ..
        } = children.last().unwrap()
        else {
            panic!()
        };
        assert_eq!(kind.as_deref(), Some("crossReference"));
        assert!(
            matches!(&n[0], Inline::Reference { target, .. } if target.as_deref() == Some("John.1.1"))
        );
        assert_eq!(text_of(n), "John 1:1; Heb 11:3");
    }

    #[test]
    fn begin_paragraph_line_breaks_split_paragraphs() {
        let b = chapter(&[
            (0, r#"<lb type="x-begin-paragraph"/> "#),
            (1, "First. "),
            (2, r#"<lb type="x-begin-paragraph"/>Second."#),
        ]);
        assert_eq!(b.blocks.len(), 2);
        assert_eq!(para(&b.blocks[0]), "[1]First.");
        assert_eq!(para(&b.blocks[1]), "[2]Second.");
    }

    #[test]
    fn unknown_elements_keep_their_text() {
        let b = chapter(&[(
            1,
            r#"A <foreign xml:lang="he">shalom</foreign> <seg type="x-paseq">׀</seg> b"#,
        )]);
        assert_eq!(para(&b.blocks[0]), "[1]A shalom ׀ b");
    }

    #[test]
    fn variants_stay_out_of_the_running_text_but_in_the_tree() {
        let b = chapter(&[(1, r#"A <rdg type="x-v">other</rdg> b"#)]);
        let Block::Paragraph { children } = &b.blocks[0] else {
            panic!()
        };
        assert!(children.iter().any(|i| matches!(i, Inline::Variant { .. })));
    }

    #[test]
    fn a_verse_with_no_text_gets_no_number() {
        let b = chapter(&[(1, "One. "), (2, ""), (3, "Three.")]);
        assert_eq!(para(&b.blocks[0]), "[1]One. [3]Three.");
        assert!(has_verses(&b.blocks));
        let empty = chapter(&[(0, ""), (1, ""), (2, " ")]);
        assert_eq!(empty.blocks, []);
        assert!(!has_verses(&empty.blocks));
    }

    #[test]
    fn warnings_are_counted() {
        let b = chapter(&[(1, "<p>unclosed")]);
        assert!(b.warnings > 0);
    }

    #[test]
    fn labels() {
        assert_eq!(label(1), "a");
        assert_eq!(label(26), "z");
        assert_eq!(label(27), "aa");
        assert_eq!(label(52), "az");
        assert_eq!(label(53), "ba");
    }
}
