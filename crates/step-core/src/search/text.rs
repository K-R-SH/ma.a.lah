//! The text of a verse as it is searched: what the person reads, without notes.
//!
//! In: the words of the verse, quotations, divine names, emphasis, added words, and headings the
//! module marks as part of the verse (`canonical`, a psalm title). Out: notes and the references
//! inside them, alternate readings, and other headings. A line or paragraph boundary is a space.
//! Index, results and Strong's matches all come from this one function.

use std::ops::Range;

use jsword_rs::osis::{Document, Heading, Node};

use crate::study::StrongsNumber;

/// A verse as one string, with the Strong's numbers of its tagged words.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VerseText {
    pub text: String,
    /// The stretch of `text` each tagged word covers, and its numbers.
    pub tagged: Vec<(Range<usize>, Vec<StrongsNumber>)>,
}

#[must_use]
pub fn verse_text(doc: &Document) -> VerseText {
    let mut out = VerseText::default();
    walk(&doc.nodes, &mut out);
    out
}

/// The headings above or inside a verse that are not part of its text, each as one string.
pub(crate) fn headings(doc: &Document) -> Vec<String> {
    let mut out = Vec::new();
    collect(&doc.nodes, &mut out);
    out
}

fn collect(nodes: &[Node], out: &mut Vec<String>) {
    for node in nodes {
        match node {
            // A "parallel" heading is a list of references under the heading proper.
            Node::Heading(h) if !canonical(h) && h.kind.as_deref() != Some("parallel") => {
                let mut text = VerseText::default();
                walk(&h.children, &mut text);
                let text = text.text.split_whitespace().collect::<Vec<_>>().join(" ");
                if !text.is_empty() {
                    out.push(text);
                }
            }
            Node::Heading(_) | Node::Note(_) | Node::Variant(_) => {}
            node => collect(node.children(), out),
        }
    }
}

/// True for a heading that is part of the verse, such as a psalm's title.
fn canonical(h: &Heading) -> bool {
    h.attrs.iter().any(|(k, v)| k == "canonical" && v == "true")
}

fn space(out: &mut VerseText) {
    if !out.text.is_empty() && !out.text.ends_with(char::is_whitespace) {
        out.text.push(' ');
    }
}

fn block(children: &[Node], out: &mut VerseText) {
    space(out);
    walk(children, out);
    space(out);
}

fn walk(nodes: &[Node], out: &mut VerseText) {
    for node in nodes {
        match node {
            Node::Text { text } => out.text.push_str(text),
            Node::Word(w) => {
                let start = out.text.len();
                walk(&w.children, out);
                let numbers: Vec<_> = w
                    .strongs
                    .iter()
                    .filter_map(|s| StrongsNumber::parse(s))
                    .collect();
                if !numbers.is_empty() {
                    out.tagged.push((start..out.text.len(), numbers));
                }
            }
            Node::Note(_) | Node::Variant(_) => {}
            Node::Heading(h) => {
                if canonical(h) {
                    block(&h.children, out);
                } else {
                    space(out);
                }
            }
            Node::Paragraph(b) | Node::LineGroup(b) => block(&b.children, out),
            Node::Line(l) => block(&l.children, out),
            Node::Division(d) => block(&d.children, out),
            Node::Table(p) | Node::Row(p) | Node::Cell(p) | Node::List(p) | Node::Item(p) => {
                block(&p.children, out);
            }
            Node::Verse(v) => walk(&v.children, out),
            Node::Reference(r) => walk(&r.children, out),
            Node::Quote(q) => walk(&q.children, out),
            Node::DivineName(p) | Node::Entry(p) | Node::Def(p) => walk(&p.children, out),
            Node::Emphasis(e) => walk(&e.children, out),
            Node::Transchange(t) => walk(&t.children, out),
            Node::Orth(o) => walk(&o.children, out),
            Node::Pron(o) => walk(&o.children, out),
            Node::Unknown(u) => {
                if u.tag == "lb" || u.tag == "milestone" {
                    space(out);
                }
                walk(&u.children, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![expect(clippy::string_slice, reason = "a test may panic")]

    use super::*;
    use jsword_rs::osis::parse;

    fn text(raw: &str) -> String {
        verse_text(&parse(raw)).text.trim().to_owned()
    }

    #[test]
    fn notes_and_variants_are_left_out() {
        assert_eq!(
            text(
                r#"born again<note type="study">from <reference osisRef="John.3.3">above</reference></note>."#
            ),
            "born again."
        );
        assert_eq!(text(r#"a<seg type="x-variant">b</seg>c"#), "ac");
    }

    #[test]
    fn only_a_heading_of_the_verse_is_searched() {
        assert_eq!(
            text(r#"<title canonical="true" type="psalm">A Psalm of David.</title>The LORD"#),
            "A Psalm of David. The LORD"
        );
        assert_eq!(text("<title>The Shepherd</title>The LORD"), "The LORD");
    }

    #[test]
    fn lines_and_paragraphs_separate_words() {
        assert_eq!(
            text(r#"<l level="1">The <divineName>Lord</divineName></l><l level="2">is</l>"#),
            "The Lord is"
        );
        assert_eq!(text("one<lb/>two"), "one two");
    }

    #[test]
    fn tagged_words_keep_their_place_and_numbers() {
        let v = verse_text(&parse(
            r#"<w lemma="strong:H07225">בְּרֵאשִׁ֖ית</w> <w lemma="strong:H01254a strong:H0853">בָּרָ֣א</w>"#,
        ));
        let got: Vec<(&str, Vec<String>)> = v
            .tagged
            .iter()
            .map(|(r, n)| {
                (
                    &v.text[r.clone()],
                    n.iter().map(ToString::to_string).collect(),
                )
            })
            .collect();
        assert_eq!(
            got,
            [
                ("בְּרֵאשִׁ֖ית", vec!["H7225".to_owned()]),
                ("בָּרָ֣א", vec!["H1254A".to_owned(), "H853".to_owned()]),
            ]
        );
    }
}
