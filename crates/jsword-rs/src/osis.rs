//! The document model: raw OSIS text of a verse as a typed tree.
//!
//! [`parse`] reads the text a SWORD OSIS module holds for one verse (a fragment: it may open or
//! close elements that belong to neighbouring verses) and returns a [`Document`]: a list of
//! [`Node`]s plus the warnings from any repair. The tree is plain structs and enums with serde,
//! so the same value goes over Tauri IPC as JSON, into tests and into a web build. No XSLT, no DOM
//! (ADR 0003).
//!
//! Rules:
//!
//! - **Lossless.** An element with no node type of its own becomes [`Node::Unknown`] with its tag,
//!   attributes and children. Attributes the model has no field for stay in the node's `attrs`.
//! - **Tolerant.** Parsing never fails; see [`crate::xml`] for the repairs.
//! - **Java parity.** Like `JSword`'s `OSISFilter`, a bare `<div>`, `</div>`, `</chapter>`,
//!   `<speech>` and `</speech>` become milestones (`<div sID="xyz"/>` and so on) before parsing.
//!   On well-formed text the element and text structure equals `JSword`'s normalised OSIS; the
//!   golden tests compare it (see [`structure`]).
//!
//! Milestoned elements (`<l sID=".."/> ... <l eID=".."/>`, as osis2mod writes poetry and
//! paragraphs) stay milestones here: `sid` or `eid` is set and there are no children. Turning
//! them into nested containers is the renderer's job, since a pair can span verses.

use crate::xml::{self, Element, Warning, Xml};
use serde::{Deserialize, Serialize};

/// Attributes with no typed field, in source order.
pub type Attrs = Vec<(String, String)>;

fn no_attrs(a: &Attrs) -> bool {
    a.is_empty()
}
fn no_children(c: &[Node]) -> bool {
    c.is_empty()
}
fn no_strings(v: &[String]) -> bool {
    v.is_empty()
}

/// A word (`<w>`) with its study data.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Word {
    /// Strong's numbers, without the `strong:` prefix: `H430`, `G3588`.
    #[serde(default, skip_serializing_if = "no_strings")]
    pub strongs: Vec<String>,
    /// Other lemma tokens, as written: `lemma.BSBlex:Μακάριοι`.
    #[serde(default, skip_serializing_if = "no_strings")]
    pub lemma: Vec<String>,
    /// Morphology tokens, as written: `robinson:N-DSF`.
    #[serde(default, skip_serializing_if = "no_strings")]
    pub morph: Vec<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// A verse boundary or a verse container.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Verse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub osis_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eid: Option<String>,
    /// The verse number from the `n` attribute.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// A `<div>`: a section, or the milestone that starts or ends one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Division {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eid: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// A paragraph (`<p>`) or a group of poetry lines (`<lg>`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Block {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eid: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// A poetry line (`<l>`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Line {
    /// Indentation level from the `level` attribute (1 is the usual first level).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indent: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eid: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// A title or heading (`<title>`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Heading {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// A note (`<note>`): footnote, cross-reference note, translator note.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Note {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The note's marker (`n`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// A reference (`<reference>`), usually a cross-reference link.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Reference {
    /// The `osisRef` target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// A quotation (`<q>`). `who="Jesus"` marks the words of Jesus.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Quote {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eid: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// Highlighted text (`<hi>`): italic, bold, small caps and so on.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Emphasis {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// Text the translators added, deleted or changed (`<transChange>`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Transchange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// An alternate reading: `<rdg>`, `<rdgGrp>` or `<seg type="x-variant">`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Variant {
    /// The element it came from: `rdg`, `rdgGrp` or `seg`.
    pub tag: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// An element with only attributes and children: divine name, table parts, list parts.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Plain {
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// A headword or other form of a dictionary entry (TEI `<orth>`): the headword itself, its
/// transliteration (`type="trans"`) or a legacy spelling (`type="writing"`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Orth {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// How the form is set (`rend`): `bold`, `italic`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rend: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// The pronunciation of a dictionary entry (TEI `<pron>`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Pron {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rend: Option<String>,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// An element the model does not know, kept whole.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Unknown {
    pub tag: String,
    #[serde(default, skip_serializing_if = "no_attrs")]
    pub attrs: Attrs,
    #[serde(default, skip_serializing_if = "no_children")]
    pub children: Vec<Node>,
}

/// One node of the document tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Node {
    Text {
        text: String,
    },
    Word(Word),
    Verse(Verse),
    Division(Division),
    Paragraph(Block),
    LineGroup(Block),
    Line(Line),
    Heading(Heading),
    Note(Note),
    Reference(Reference),
    Quote(Quote),
    DivineName(Plain),
    Emphasis(Emphasis),
    Transchange(Transchange),
    Variant(Variant),
    Table(Plain),
    Row(Plain),
    Cell(Plain),
    List(Plain),
    Item(Plain),
    /// A dictionary entry (TEI `<entryFree>`).
    Entry(Plain),
    /// A headword, transliteration or other form (TEI `<orth>`).
    Orth(Orth),
    /// The pronunciation (TEI `<pron>`).
    Pron(Pron),
    /// The definition (TEI `<def>`).
    Def(Plain),
    Unknown(Unknown),
}

/// The parsed text of one verse.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub nodes: Vec<Node>,
    /// Repairs made while parsing. Empty when the text was well-formed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<Warning>,
}

// ---------------------------------------------------------------------------------------------
// Parsing

/// Parse the raw OSIS text of a verse.
pub fn parse(raw: &str) -> Document {
    let text = milestone_divs(raw);
    let fragment = xml::parse_fragment(&text);
    Document {
        nodes: fragment.nodes.into_iter().map(convert).collect(),
        warnings: fragment.warnings,
    }
}

/// A plain-text entry as a document: one text node per line with a line break between lines, as
/// `JSword`'s plain-text filter makes it. Nothing in the text is read as markup, so `<` stays text.
/// An empty line has no text node, only its line breaks.
#[must_use]
pub fn plain_text_document(raw: &str) -> Document {
    let mut nodes = Vec::new();
    for (i, line) in raw.split('\n').enumerate() {
        if i > 0 {
            nodes.push(Node::Unknown(Unknown {
                tag: "lb".into(),
                attrs: Attrs::new(),
                children: Vec::new(),
            }));
        }
        if !line.is_empty() {
            nodes.push(Node::Text { text: line.into() });
        }
    }
    Document {
        nodes,
        warnings: Vec::new(),
    }
}

/// `JSword`'s `OSISFilter` turns these five bare tags into milestones before parsing. Warning
/// offsets after such a replacement refer to the rewritten text.
fn milestone_divs(raw: &str) -> String {
    if !raw.contains("<div>")
        && !raw.contains("</div>")
        && !raw.contains("</chapter>")
        && !raw.contains("<speech>")
        && !raw.contains("</speech>")
    {
        return raw.to_string();
    }
    raw.replace("<div>", "<div sID=\"xyz\"/>")
        .replace("</div>", "<div eID=\"xyz\"/>")
        .replace("</chapter>", "<chapter eID=\"xyz\"/>")
        .replace("<speech>", "<speech sID=\"xyz\"/>")
        .replace("</speech>", "<speech eID=\"xyz\"/>")
}

fn take(attrs: &mut Attrs, name: &str) -> Option<String> {
    let i = attrs.iter().position(|(k, _)| k == name)?;
    Some(attrs.remove(i).1)
}

/// Take a number attribute; a value that is not a number stays in `attrs`.
fn take_num(attrs: &mut Attrs, name: &str) -> Option<u32> {
    let i = attrs.iter().position(|(k, _)| k == name)?;
    let n = attrs.get(i)?.1.trim().parse::<u32>().ok()?;
    attrs.remove(i);
    Some(n)
}

fn tokens(value: Option<String>) -> Vec<String> {
    value
        .map(|v| v.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default()
}

pub(crate) fn convert(x: Xml) -> Node {
    let e = match x {
        Xml::Text(text) => return Node::Text { text },
        Xml::Element(e) => e,
    };
    let Element {
        name,
        mut attrs,
        children,
    } = e;
    let children: Vec<Node> = children.into_iter().map(convert).collect();
    let variant_seg = name == "seg" && attrs.iter().any(|(k, v)| k == "type" && v == "x-variant");
    match name.as_str() {
        "w" => {
            let mut strongs = Vec::new();
            let mut lemma = Vec::new();
            for t in tokens(take(&mut attrs, "lemma")) {
                match t.strip_prefix("strong:") {
                    Some(s) => strongs.push(s.to_string()),
                    None => lemma.push(t),
                }
            }
            let morph = tokens(take(&mut attrs, "morph"));
            Node::Word(Word {
                strongs,
                lemma,
                morph,
                attrs,
                children,
            })
        }
        "verse" => Node::Verse(Verse {
            osis_id: take(&mut attrs, "osisID"),
            sid: take(&mut attrs, "sID"),
            eid: take(&mut attrs, "eID"),
            number: take_num(&mut attrs, "n"),
            attrs,
            children,
        }),
        "div" => Node::Division(Division {
            kind: take(&mut attrs, "type"),
            sid: take(&mut attrs, "sID"),
            eid: take(&mut attrs, "eID"),
            attrs,
            children,
        }),
        "p" => Node::Paragraph(Block {
            kind: take(&mut attrs, "type"),
            sid: take(&mut attrs, "sID"),
            eid: take(&mut attrs, "eID"),
            attrs,
            children,
        }),
        "lg" => Node::LineGroup(Block {
            kind: take(&mut attrs, "type"),
            sid: take(&mut attrs, "sID"),
            eid: take(&mut attrs, "eID"),
            attrs,
            children,
        }),
        "l" => Node::Line(Line {
            indent: take_num(&mut attrs, "level"),
            kind: take(&mut attrs, "type"),
            sid: take(&mut attrs, "sID"),
            eid: take(&mut attrs, "eID"),
            attrs,
            children,
        }),
        "title" => Node::Heading(Heading {
            level: take_num(&mut attrs, "level"),
            kind: take(&mut attrs, "type"),
            attrs,
            children,
        }),
        "note" => Node::Note(Note {
            kind: take(&mut attrs, "type"),
            marker: take(&mut attrs, "n"),
            placement: take(&mut attrs, "placement"),
            attrs,
            children,
        }),
        "reference" => Node::Reference(Reference {
            target: take(&mut attrs, "osisRef"),
            kind: take(&mut attrs, "type"),
            attrs,
            children,
        }),
        "q" => Node::Quote(Quote {
            who: take(&mut attrs, "who"),
            level: take_num(&mut attrs, "level"),
            kind: take(&mut attrs, "type"),
            sid: take(&mut attrs, "sID"),
            eid: take(&mut attrs, "eID"),
            attrs,
            children,
        }),
        "divineName" => Node::DivineName(Plain { attrs, children }),
        "hi" => Node::Emphasis(Emphasis {
            style: take(&mut attrs, "type"),
            attrs,
            children,
        }),
        "transChange" => Node::Transchange(Transchange {
            kind: take(&mut attrs, "type"),
            attrs,
            children,
        }),
        "rdg" | "rdgGrp" => Node::Variant(Variant {
            tag: name,
            kind: take(&mut attrs, "type"),
            attrs,
            children,
        }),
        "seg" if variant_seg => Node::Variant(Variant {
            tag: name,
            kind: take(&mut attrs, "type"),
            attrs,
            children,
        }),
        "table" => Node::Table(Plain { attrs, children }),
        "row" => Node::Row(Plain { attrs, children }),
        "cell" => Node::Cell(Plain { attrs, children }),
        "list" => Node::List(Plain { attrs, children }),
        "item" => Node::Item(Plain { attrs, children }),
        "entryFree" => Node::Entry(Plain { attrs, children }),
        "orth" => Node::Orth(Orth {
            kind: take(&mut attrs, "type"),
            rend: take(&mut attrs, "rend"),
            attrs,
            children,
        }),
        "pron" => Node::Pron(Pron {
            rend: take(&mut attrs, "rend"),
            attrs,
            children,
        }),
        "def" => Node::Def(Plain { attrs, children }),
        _ => Node::Unknown(Unknown {
            tag: name,
            attrs,
            children,
        }),
    }
}

// ---------------------------------------------------------------------------------------------
// Reading the tree back

impl Node {
    /// The OSIS element this node came from.
    #[must_use]
    pub fn tag(&self) -> &str {
        match self {
            Node::Text { .. } => "#text",
            Node::Word(_) => "w",
            Node::Verse(_) => "verse",
            Node::Division(_) => "div",
            Node::Paragraph(_) => "p",
            Node::LineGroup(_) => "lg",
            Node::Line(_) => "l",
            Node::Heading(_) => "title",
            Node::Note(_) => "note",
            Node::Reference(_) => "reference",
            Node::Quote(_) => "q",
            Node::DivineName(_) => "divineName",
            Node::Emphasis(_) => "hi",
            Node::Transchange(_) => "transChange",
            Node::Variant(v) => &v.tag,
            Node::Table(_) => "table",
            Node::Row(_) => "row",
            Node::Cell(_) => "cell",
            Node::List(_) => "list",
            Node::Item(_) => "item",
            Node::Entry(_) => "entryFree",
            Node::Orth(_) => "orth",
            Node::Pron(_) => "pron",
            Node::Def(_) => "def",
            Node::Unknown(u) => &u.tag,
        }
    }

    #[must_use]
    pub fn children(&self) -> &[Node] {
        match self {
            Node::Text { .. } => &[],
            Node::Word(n) => &n.children,
            Node::Verse(n) => &n.children,
            Node::Division(n) => &n.children,
            Node::Paragraph(n) | Node::LineGroup(n) => &n.children,
            Node::Line(n) => &n.children,
            Node::Heading(n) => &n.children,
            Node::Note(n) => &n.children,
            Node::Reference(n) => &n.children,
            Node::Quote(n) => &n.children,
            Node::DivineName(n)
            | Node::Table(n)
            | Node::Row(n)
            | Node::Cell(n)
            | Node::List(n)
            | Node::Item(n)
            | Node::Entry(n)
            | Node::Def(n) => &n.children,
            Node::Orth(n) => &n.children,
            Node::Pron(n) => &n.children,
            Node::Emphasis(n) => &n.children,
            Node::Transchange(n) => &n.children,
            Node::Variant(n) => &n.children,
            Node::Unknown(n) => &n.children,
        }
    }

    #[must_use]
    pub fn children_mut(&mut self) -> &mut [Node] {
        match self {
            Node::Text { .. } => &mut [],
            Node::Word(n) => &mut n.children,
            Node::Verse(n) => &mut n.children,
            Node::Division(n) => &mut n.children,
            Node::Paragraph(n) | Node::LineGroup(n) => &mut n.children,
            Node::Line(n) => &mut n.children,
            Node::Heading(n) => &mut n.children,
            Node::Note(n) => &mut n.children,
            Node::Reference(n) => &mut n.children,
            Node::Quote(n) => &mut n.children,
            Node::DivineName(n)
            | Node::Table(n)
            | Node::Row(n)
            | Node::Cell(n)
            | Node::List(n)
            | Node::Item(n)
            | Node::Entry(n)
            | Node::Def(n) => &mut n.children,
            Node::Orth(n) => &mut n.children,
            Node::Pron(n) => &mut n.children,
            Node::Emphasis(n) => &mut n.children,
            Node::Transchange(n) => &mut n.children,
            Node::Variant(n) => &mut n.children,
            Node::Unknown(n) => &mut n.children,
        }
    }

    /// The names of the attributes the element had, typed or not, in no particular order.
    #[must_use]
    pub fn attr_names(&self) -> Vec<&str> {
        fn push<'a>(v: &mut Vec<&'a str>, rest: &'a Attrs, typed: &[(&'static str, bool)]) {
            for (name, present) in typed {
                if *present {
                    v.push(name);
                }
            }
            v.extend(rest.iter().map(|(k, _)| k.as_str()));
        }
        let mut v = Vec::new();
        match self {
            Node::Text { .. } => {}
            Node::Word(n) => push(
                &mut v,
                &n.attrs,
                &[
                    ("lemma", !n.strongs.is_empty() || !n.lemma.is_empty()),
                    ("morph", !n.morph.is_empty()),
                ],
            ),
            Node::Verse(n) => push(
                &mut v,
                &n.attrs,
                &[
                    ("osisID", n.osis_id.is_some()),
                    ("sID", n.sid.is_some()),
                    ("eID", n.eid.is_some()),
                    ("n", n.number.is_some()),
                ],
            ),
            Node::Division(n) => push(
                &mut v,
                &n.attrs,
                &[
                    ("type", n.kind.is_some()),
                    ("sID", n.sid.is_some()),
                    ("eID", n.eid.is_some()),
                ],
            ),
            Node::Paragraph(n) | Node::LineGroup(n) => push(
                &mut v,
                &n.attrs,
                &[
                    ("type", n.kind.is_some()),
                    ("sID", n.sid.is_some()),
                    ("eID", n.eid.is_some()),
                ],
            ),
            Node::Line(n) => push(
                &mut v,
                &n.attrs,
                &[
                    ("level", n.indent.is_some()),
                    ("type", n.kind.is_some()),
                    ("sID", n.sid.is_some()),
                    ("eID", n.eid.is_some()),
                ],
            ),
            Node::Heading(n) => push(
                &mut v,
                &n.attrs,
                &[("level", n.level.is_some()), ("type", n.kind.is_some())],
            ),
            Node::Note(n) => push(
                &mut v,
                &n.attrs,
                &[
                    ("type", n.kind.is_some()),
                    ("n", n.marker.is_some()),
                    ("placement", n.placement.is_some()),
                ],
            ),
            Node::Reference(n) => push(
                &mut v,
                &n.attrs,
                &[("osisRef", n.target.is_some()), ("type", n.kind.is_some())],
            ),
            Node::Quote(n) => push(
                &mut v,
                &n.attrs,
                &[
                    ("who", n.who.is_some()),
                    ("level", n.level.is_some()),
                    ("type", n.kind.is_some()),
                    ("sID", n.sid.is_some()),
                    ("eID", n.eid.is_some()),
                ],
            ),
            Node::Emphasis(n) => push(&mut v, &n.attrs, &[("type", n.style.is_some())]),
            Node::Transchange(n) => push(&mut v, &n.attrs, &[("type", n.kind.is_some())]),
            Node::Variant(n) => push(&mut v, &n.attrs, &[("type", n.kind.is_some())]),
            Node::DivineName(n)
            | Node::Table(n)
            | Node::Row(n)
            | Node::Cell(n)
            | Node::List(n)
            | Node::Item(n)
            | Node::Entry(n)
            | Node::Def(n) => push(&mut v, &n.attrs, &[]),
            Node::Orth(n) => push(
                &mut v,
                &n.attrs,
                &[("type", n.kind.is_some()), ("rend", n.rend.is_some())],
            ),
            Node::Pron(n) => push(&mut v, &n.attrs, &[("rend", n.rend.is_some())]),
            Node::Unknown(n) => push(&mut v, &n.attrs, &[]),
        }
        v
    }
}

/// The tree's structure as one string, the form the golden tests compare with `JSword`.
///
/// An element is `name[sorted attribute names](children);` (the parentheses are left out when
/// there are no children) and a text run is `T<length in UTF-16 units>`. This is the same walk
/// `tools/golden/OsisDump.java` makes over `JSword`'s normalised OSIS.
#[must_use]
pub fn structure(nodes: &[Node]) -> String {
    let mut out = String::new();
    for n in nodes {
        write_structure(n, &mut out);
    }
    out
}

fn write_structure(n: &Node, out: &mut String) {
    if let Node::Text { text } = n {
        out.push('T');
        out.push_str(&text.encode_utf16().count().to_string());
    } else {
        let mut names = n.attr_names();
        names.sort_unstable();
        out.push_str(n.tag());
        out.push_str(&["[", &names.join(","), "]"].concat());
        if !n.children().is_empty() {
            out.push('(');
            for c in n.children() {
                write_structure(c, out);
            }
            out.push(')');
        }
        out.push(';');
    }
}

/// All text of the tree in document order, each run followed by U+0001, as `JSword`'s dump does.
#[must_use]
pub fn text_runs(nodes: &[Node]) -> String {
    fn go(n: &Node, out: &mut String) {
        match n {
            Node::Text { text } => {
                out.push_str(text);
                out.push('\u{1}');
            }
            _ => n.children().iter().for_each(|c| go(c, out)),
        }
    }
    let mut out = String::new();
    for n in nodes {
        go(n, &mut out);
    }
    out
}

/// Counts of words, words with Strong's numbers and words with morphology, as in the Java dump.
#[must_use]
pub fn word_counts(nodes: &[Node]) -> (usize, usize, usize) {
    fn go(n: &Node, c: &mut (usize, usize, usize)) {
        if let Node::Word(w) = n {
            c.0 += 1;
            if !w.strongs.is_empty() {
                c.1 += 1;
            }
            if !w.morph.is_empty() {
                c.2 += 1;
            }
        }
        n.children().iter().for_each(|k| go(k, c));
    }
    let mut c = (0, 0, 0);
    for n in nodes {
        go(n, &mut c);
    }
    c
}

/// The plain text of the tree: text runs joined, notes left out.
#[must_use]
pub fn plain_text(nodes: &[Node]) -> String {
    fn go(n: &Node, out: &mut String) {
        match n {
            Node::Text { text } => out.push_str(text),
            Node::Note(_) => {}
            _ => n.children().iter().for_each(|c| go(c, out)),
        }
    }
    let mut out = String::new();
    for n in nodes {
        go(n, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const GREEK: &str = "<orth>\u{3b6}\u{3c9}\u{3ae}</orth><lb/>\n<orth type=\"writing\">zwhv</orth> <orth rend=\"bold\" type=\"trans\">zoe</orth> <pron rend=\"italic\">{dzo-ay'}</pron>\n<def>\n from 2198; life\n<lb/> see GREEK for 2198\n</def>\n\n</entryFree>";

    #[test]
    fn tei_entry_parts_are_typed() {
        let d = parse(GREEK);
        let kinds: Vec<(Option<&str>, Option<&str>)> = d
            .nodes
            .iter()
            .filter_map(|n| match n {
                Node::Orth(o) => Some((o.kind.as_deref(), o.rend.as_deref())),
                _ => None,
            })
            .collect();
        assert_eq!(
            kinds,
            vec![
                (None, None),
                (Some("writing"), None),
                (Some("trans"), Some("bold"))
            ]
        );
        let Some(Node::Pron(p)) = d.nodes.iter().find(|n| matches!(n, Node::Pron(_))) else {
            panic!("no pron")
        };
        assert_eq!(p.rend.as_deref(), Some("italic"));
        assert_eq!(plain_text(&p.children), "{dzo-ay'}");
        let Some(Node::Def(def)) = d.nodes.iter().find(|n| matches!(n, Node::Def(_))) else {
            panic!("no def")
        };
        assert!(plain_text(&def.children).contains("from 2198; life"));
        assert!(def
            .children
            .iter()
            .any(|n| matches!(n, Node::Unknown(u) if u.tag == "lb")));
    }

    #[test]
    fn stray_closing_tag_is_a_counted_warning() {
        let d = parse(GREEK);
        assert_eq!(d.warnings.len(), 1);
        assert!(d.warnings[0].message.contains("entryFree"));
        // text after the stray tag is kept
        let d = parse("<def>one</def></entryFree> after");
        assert_eq!(d.warnings.len(), 1);
        assert_eq!(plain_text(&d.nodes), "one after");
    }

    #[test]
    fn entry_wrapper_is_typed_and_other_tei_is_kept() {
        let d = parse("<entryFree n=\"1\"><orth>a</orth><gloss rend=\"x\">b</gloss></entryFree>");
        let Node::Entry(e) = &d.nodes[0] else {
            panic!("{:?}", d.nodes)
        };
        assert_eq!(e.attrs, vec![("n".to_string(), "1".to_string())]);
        assert!(matches!(&e.children[1], Node::Unknown(u)
            if u.tag == "gloss" && u.attrs == vec![("rend".to_string(), "x".to_string())]));
        assert_eq!(
            structure(&d.nodes),
            "entryFree[n](orth[](T1);gloss[rend](T1););"
        );
        // the tree goes to JSON and back unchanged
        let json = serde_json::to_string(&d).unwrap();
        assert_eq!(serde_json::from_str::<Document>(&json).unwrap(), d);
    }

    #[test]
    fn plain_text_entry_has_a_break_between_lines() {
        let d = plain_text_document("776  'erets  eh'-rets\nland\n\nsecond < paragraph & more");
        assert_eq!(d.warnings, []);
        assert_eq!(structure(&d.nodes), "T21lb[];T4lb[];lb[];T25");
        assert_eq!(
            plain_text(&d.nodes),
            "776  'erets  eh'-rets\nland\n\nsecond < paragraph & more".replace('\n', "")
        );
        // markup is not read: a `<` stays text
        assert!(matches!(&d.nodes[5], Node::Text { text } if text.contains('<')));
    }

    #[test]
    fn empty_entries_have_no_nodes() {
        assert_eq!(plain_text_document("").nodes, []);
        assert_eq!(parse("").nodes, []);
        assert_eq!(structure(&plain_text_document("\n").nodes), "lb[];");
    }

    #[test]
    fn plain_verse_is_one_text_node() {
        let d = parse("In the beginning");
        assert_eq!(
            d.nodes,
            vec![Node::Text {
                text: "In the beginning".into()
            }]
        );
        assert_eq!(d.warnings, []);
    }

    #[test]
    fn word_keeps_strongs_lemma_and_morph() {
        let d = parse(
            r#"<w lemma="lemma.BSBlex:Μακάριοι strong:G3107" morph="robinson:A-NPM" xlit="Latn:Makarioi">Blessed</w>"#,
        );
        let Node::Word(w) = &d.nodes[0] else {
            panic!("{:?}", d.nodes)
        };
        assert_eq!(w.strongs, vec!["G3107"]);
        assert_eq!(w.lemma, vec!["lemma.BSBlex:Μακάριοι"]);
        assert_eq!(w.morph, vec!["robinson:A-NPM"]);
        assert_eq!(
            w.attrs,
            vec![("xlit".to_string(), "Latn:Makarioi".to_string())]
        );
        assert_eq!(plain_text(&d.nodes), "Blessed");
    }

    #[test]
    fn two_strongs_numbers_on_one_word() {
        let d = parse(r#"<w lemma="strong:H702 strong:H6240">fourteen</w>"#);
        let Node::Word(w) = &d.nodes[0] else { panic!() };
        assert_eq!(w.strongs, vec!["H702", "H6240"]);
    }

    #[test]
    fn poetry_lines_carry_indentation() {
        let d = parse(r#"<lg><l level="1">first</l><l level="2">second</l></lg>"#);
        let Node::LineGroup(g) = &d.nodes[0] else {
            panic!()
        };
        let levels: Vec<_> = g
            .children
            .iter()
            .map(|n| {
                if let Node::Line(l) = n {
                    l.indent
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(levels, vec![Some(1), Some(2)]);
    }

    #[test]
    fn milestones_keep_their_ids() {
        let d = parse(r#"<l level="2" sID="gen1"/>x<l eID="gen1" level="1"/>"#);
        let Node::Line(a) = &d.nodes[0] else { panic!() };
        assert_eq!(
            (a.indent, a.sid.as_deref(), a.eid.as_deref()),
            (Some(2), Some("gen1"), None)
        );
        assert_eq!(a.children, []);
        let Node::Line(b) = &d.nodes[2] else { panic!() };
        assert_eq!(b.eid.as_deref(), Some("gen1"));
    }

    #[test]
    fn words_of_jesus_headings_notes_references() {
        let d = parse(
            r#"<title level="2" type="x-h">Beatitudes</title><q who="Jesus" marker="">Blessed</q><note type="study" n="a">see <reference osisRef="Gen.1.1">Gen 1:1</reference></note>"#,
        );
        assert_eq!(d.warnings, []);
        assert!(
            matches!(&d.nodes[0], Node::Heading(h) if h.level == Some(2) && h.kind.as_deref() == Some("x-h"))
        );
        assert!(matches!(&d.nodes[1], Node::Quote(q) if q.who.as_deref() == Some("Jesus")));
        let Node::Note(n) = &d.nodes[2] else { panic!() };
        assert_eq!(
            (n.kind.as_deref(), n.marker.as_deref()),
            (Some("study"), Some("a"))
        );
        assert!(
            matches!(&n.children[1], Node::Reference(r) if r.target.as_deref() == Some("Gen.1.1"))
        );
    }

    #[test]
    fn divine_name_emphasis_transchange_variant() {
        let d = parse(
            r#"<divineName>Lord</divineName><hi type="italic">i</hi><transChange type="added">is</transChange><seg type="x-variant" subType="x-1">v</seg><rdg type="x-v">r</rdg>"#,
        );
        let tags: Vec<_> = d.nodes.iter().map(|n| n.tag().to_string()).collect();
        assert_eq!(tags, vec!["divineName", "hi", "transChange", "seg", "rdg"]);
        assert!(
            matches!(&d.nodes[3], Node::Variant(v) if v.tag == "seg" && v.attrs == vec![("subType".to_string(), "x-1".to_string())])
        );
        assert!(matches!(&d.nodes[2], Node::Transchange(t) if t.kind.as_deref() == Some("added")));
    }

    #[test]
    fn unmodelled_elements_are_kept() {
        let d = parse(r#"<foreign xml:lang="grc" n="1"><w>λόγος</w></foreign>"#);
        let Node::Unknown(u) = &d.nodes[0] else {
            panic!()
        };
        assert_eq!(u.tag, "foreign");
        assert_eq!(u.attrs.len(), 2);
        assert!(matches!(&u.children[0], Node::Word(_)));
    }

    #[test]
    fn bare_div_becomes_milestones_like_jsword() {
        let d = parse("<div>a</div>");
        assert_eq!(structure(&d.nodes), "div[sID];T1div[eID];");
    }

    #[test]
    fn unclosed_element_still_gives_a_tree_and_a_warning() {
        let d = parse("<p>one <w lemma=\"strong:G1\">two");
        assert_eq!(d.warnings.len(), 2);
        assert_eq!(structure(&d.nodes), "p[](T4w[lemma](T3););");
    }

    #[test]
    fn a_list_end_from_the_previous_verse_does_not_lose_the_verse() {
        let d = parse("<w lemma=\"strong:H1\">x</w></item> </list> <div sID=\"g\" type=\"x-p\"/>y");
        assert_eq!(d.warnings.len(), 2);
        assert_eq!(plain_text(&d.nodes), "x  y");
    }

    #[test]
    fn json_round_trip() {
        let d = parse(
            r#"<div sID="x" type="x-p"/><l level="1" sID="a"/><q who="Jesus"><w lemma="strong:G1 lemma.X:y" morph="robinson:N" src="1">a &amp; b</w></q><foo bar="1"><!-- c --></foo>"#,
        );
        let json = serde_json::to_string(&d).unwrap();
        let back: Document = serde_json::from_str(&json).unwrap();
        assert_eq!(d, back);
        // The tree is a tagged JSON object a UI can switch on.
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["nodes"][2]["type"], "quote");
        assert_eq!(v["nodes"][2]["children"][0]["strongs"][0], "G1");
    }

    #[test]
    fn empty_fields_are_not_written() {
        let json = serde_json::to_string(&parse("<w>x</w>")).unwrap();
        assert_eq!(
            json,
            r#"{"nodes":[{"type":"word","children":[{"type":"text","text":"x"}]}]}"#
        );
    }
}
