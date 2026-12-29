//! ThML text (the markup of older commentaries such as the Treasury of Scripture Knowledge) as
//! the same [`Document`] tree [`crate::osis`] builds.
//!
//! Elements map as JSword's `book/filter/thml` maps them to OSIS; one JSword does not know stays
//! [`crate::osis::Node::Unknown`] with its children. Where this differs from JSword:
//!
//! - Text that looks like a tag and is not one, such as `<See definition 1497|,>`, stays text with
//!   a warning. JSword then removes every tag of the entry, references included.
//! - A reference that cannot be read has no target. JSword puts the unread text there.
//! - A heading holds its text. JSword leaves the heading empty.
//! - A named entity JSword does not know stays text. JSword puts a space there.

use crate::osis::{self, Document};
use crate::passage::Passage;
use crate::reference::VerseKey;
use crate::thml_entities::ENTITIES;
use crate::versification::Versification;
use crate::xml::{self, Element, Warning, Xml};

/// Elements that never have content, often written without the closing `/`.
const EMPTY: [&str; 6] = ["br", "hr", "img", "pb", "sync", "insertIndex"];

/// HTML attributes written without a value, as in `<table border>`.
const BARE: [&str; 10] = [
    "border", "checked", "compact", "disabled", "multiple", "noresize", "noshade", "nowrap",
    "readonly", "selected",
];

/// Parse the ThML text of an entry. `key` is the verse the entry belongs to: a reference such as
/// `22; 2:19` is read from there.
pub fn parse(raw: &str, key: &VerseKey) -> Document {
    let (text, mut warnings) = repair(&decode_entities(raw));
    let fragment = xml::parse_fragment(&text);
    warnings.extend(fragment.warnings);
    let nodes = to_osis(fragment.nodes, key.versification(), key);
    Document {
        nodes: nodes.into_iter().map(osis::convert).collect(),
        warnings,
    }
}

/// The length of the tag at the start of `s`, its name and whether it closes itself, if `s`
/// starts with a well-formed tag.
fn tag(s: &str) -> Option<(usize, &str, bool)> {
    let body = s.strip_prefix('<')?;
    let body = body.strip_prefix('/').unwrap_or(body);
    let name_len = body
        .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | ':' | '-' | '.')))
        .unwrap_or(body.len());
    let (name, mut rest) = body.split_at_checked(name_len)?;
    if !name.starts_with(char::is_alphabetic) {
        return None;
    }
    loop {
        let trimmed = rest.trim_start();
        let spaced = trimmed.len() < rest.len();
        rest = trimmed;
        if let Some(after) = rest.strip_prefix("/>") {
            return Some((s.len() - after.len(), name, true));
        }
        if let Some(after) = rest.strip_prefix('>') {
            return Some((s.len() - after.len(), name, false));
        }
        // An attribute: `name="value"`, `name='value'`, `name=value` or one of `BARE`.
        // Nothing here reads past the next `<` outside quotes, so a run of unfinished tags
        // is read once.
        let attr_len = rest
            .find(|c: char| c.is_whitespace() || matches!(c, '=' | '/' | '<' | '>' | '"' | '\''))
            .unwrap_or(rest.len());
        if !spaced || attr_len == 0 {
            return None;
        }
        let (attr, after) = rest.split_at(attr_len);
        let Some(value) = after.trim_start().strip_prefix('=') else {
            if !BARE.iter().any(|b| b.eq_ignore_ascii_case(attr)) {
                return None;
            }
            rest = after;
            continue;
        };
        let value = value.trim_start();
        rest = match value.chars().next()? {
            q @ ('"' | '\'') => value.get(1..)?.split_once(q)?.1,
            _ => {
                let end = value.find(|c: char| c.is_whitespace() || matches!(c, '<' | '>'))?;
                value.get(end..)?
            }
        };
    }
}

/// Turn HTML's named entities into their characters; XML knows only its own five, which the
/// XML parser reads.
fn decode_entities(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some((before, after)) = rest.split_once('&') {
        out.push_str(before);
        rest = after;
        let name_len = rest
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(rest.len());
        let (name, after) = rest.split_at(name_len);
        let known = ENTITIES.iter().find(|(n, _)| *n == name);
        match (known, after.strip_prefix(';')) {
            (Some(&(_, c)), Some(after)) => {
                out.push(c);
                rest = after;
            }
            _ => out.push('&'),
        }
    }
    out.push_str(rest);
    out
}

/// Make the mistakes commentaries hold harmless before the XML parser sees them: a `<` that does
/// not start a tag becomes text, and an empty element closes itself.
fn repair(raw: &str) -> (String, Vec<Warning>) {
    let mut out = String::with_capacity(raw.len());
    let mut warnings = Vec::new();
    let mut at = 0;
    while let Some((before, rest)) = raw
        .get(at..)
        .and_then(|r| r.find('<').and_then(|i| r.split_at_checked(i)))
    {
        let start = at + before.len();
        out.push_str(before);
        if rest.starts_with("<!--") {
            let end = rest.find("-->").map_or(rest.len(), |e| e + 3);
            out.push_str(rest.get(..end).unwrap_or(rest));
            at = start + end;
        } else if let Some((len, name, closed)) = tag(rest) {
            let empty = EMPTY.iter().any(|e| e.eq_ignore_ascii_case(name));
            if empty && rest.starts_with("</") {
                // Its start tag has already closed itself.
            } else if empty && !closed {
                out.push_str(rest.get(..len - 1).unwrap_or(rest));
                out.push_str("/>");
            } else {
                out.push_str(rest.get(..len).unwrap_or(rest));
            }
            at = start + len;
        } else {
            warnings.push(Warning {
                offset: start,
                message: "'<' does not start a tag".into(),
            });
            out.push_str("&lt;");
            at = start + 1;
        }
    }
    out.push_str(raw.get(at..).unwrap_or_default());
    (out, warnings)
}

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<Xml>) -> Xml {
    Xml::Element(Element {
        name: name.into(),
        attrs: attrs.iter().map(|&(k, v)| (k.into(), v.into())).collect(),
        children,
    })
}

fn attr<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

fn text_of(nodes: &[Xml], out: &mut String) {
    for n in nodes {
        match n {
            Xml::Text(t) => out.push_str(t),
            Xml::Element(e) => text_of(&e.children, out),
        }
    }
}

/// The `osisRef` of a reference list read from the entry's verse.
fn target(v11n: &'static Versification, key: &VerseKey, text: &str) -> Option<String> {
    let passage = Passage::parse_from(v11n, text, key).ok()?;
    (!passage.is_empty()).then(|| passage.joined_osis_ref())
}

/// The ThML tree as the OSIS tree it stands for.
fn to_osis(nodes: Vec<Xml>, v11n: &'static Versification, key: &VerseKey) -> Vec<Xml> {
    let mut out: Vec<Xml> = Vec::new();
    for node in nodes {
        let e = match node {
            Xml::Text(t) => {
                out.push(Xml::Text(t));
                continue;
            }
            Xml::Element(e) => e,
        };
        let lower = e.name.to_ascii_lowercase();
        if lower == "sync" {
            sync(&mut out, e);
            continue;
        }
        let Element {
            name,
            mut attrs,
            children,
        } = e;
        let children = to_osis(children, v11n, key);
        let hi = |style: &str, children| element("hi", &[("type", style)], children);
        let node = match lower.as_str() {
            "scripref" => {
                let mut text = String::new();
                let passage = attr(&attrs, "passage");
                if passage.is_none() {
                    text_of(&children, &mut text);
                }
                if let Some(t) = target(v11n, key, passage.unwrap_or(&text)) {
                    attrs.retain(|(k, _)| k != "passage");
                    attrs.push(("osisRef".into(), t));
                }
                Xml::Element(Element {
                    name: "reference".into(),
                    attrs,
                    children,
                })
            }
            "a" => {
                if let Some(href) = attrs.iter_mut().find(|(k, _)| k == "href") {
                    href.0 = "osisRef".into();
                }
                Xml::Element(Element {
                    name: "reference".into(),
                    attrs,
                    children,
                })
            }
            "b" | "strong" => hi("bold", children),
            "i" | "em" => hi("italic", children),
            "u" => hi("underline", children),
            "s" => hi("line-through", children),
            "big" => hi("x-big", children),
            "small" => hi("x-small", children),
            "sub" => hi("sub", children),
            "sup" => hi("super", children),
            "tt" => hi("x-tt", children),
            "br" => element("lb", &[], children),
            "p" | "scripture" => element("p", &[], children),
            "div" if attr(&attrs, "type") == Some("variant") => {
                element("seg", &[("type", "x-variant")], children)
            }
            "div" | "div1" | "div2" | "div3" | "div4" | "div5" | "div6" => {
                element("div", &[], children)
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => element(
                "title",
                &[("level", lower.trim_start_matches('h'))],
                children,
            ),
            "note" => element("note", &[("type", "x-StudyNote")], children),
            "q" => element("q", &[], children),
            "blockquote" | "citation" => element("q", &[("type", "blockquote")], children),
            "ul" | "dl" => element("list", &[("type", "x-unordered")], children),
            "ol" => element("list", &[("type", "x-ordered")], children),
            "li" | "dd" | "dt" => element("item", &[], children),
            "table" => element("table", &[], children),
            "tr" => element("row", &[], children),
            "td" => element("cell", &[], children),
            "th" => element("cell", &[], vec![hi("bold", children)]),
            "verse" => element("lg", &[], children),
            // Wrappers JSword removes, keeping what they hold.
            "span" | "html" | "body" | "thead" | "tbody" | "tfoot" | "pre" | "bdo" | "fieldset"
            | "frameset" => {
                out.extend(children);
                continue;
            }
            // Parts of a web page that are not text of the entry.
            "applet" | "area" | "base" | "basefont" | "button" | "col" | "colgroup" | "form"
            | "frame" | "head" | "iframe" | "input" | "link" | "map" | "meta" | "noscript"
            | "object" | "optgroup" | "option" | "param" | "script" | "select" | "style"
            | "textarea" | "title" => continue,
            _ => Xml::Element(Element {
                name,
                attrs,
                children,
            }),
        };
        out.push(node);
    }
    out
}

/// `<sync type="Strongs" value="H430"/>` describes the word before it.
fn sync(out: &mut Vec<Xml>, e: Element) {
    let value = attr(&e.attrs, "value").unwrap_or_default();
    let (name, value) = match attr(&e.attrs, "type") {
        Some("Strongs") => ("lemma", format!("strong:{value}")),
        Some("morph") => ("morph", format!("robinson:{value}")),
        Some("lemma") => ("lemma", format!("lemma:{value}")),
        _ => return out.push(Xml::Element(e)),
    };
    match out.pop() {
        Some(Xml::Element(mut word)) if word.name == "w" => {
            match word.attrs.iter_mut().find(|(k, _)| k == name) {
                Some((_, list)) => {
                    list.push(' ');
                    list.push_str(&value);
                }
                None => word.attrs.push((name.into(), value)),
            }
            out.push(Xml::Element(word));
        }
        Some(text @ Xml::Text(_)) => out.push(element("w", &[(name, &value)], vec![text])),
        other => {
            out.extend(other);
            out.push(Xml::Element(e));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::osis::Node;

    fn text_runs(nodes: &[Node]) -> String {
        crate::osis::text_runs(nodes).replace('\u{1}', "")
    }

    fn kjv() -> &'static Versification {
        Versification::by_name("KJV").unwrap()
    }

    fn at(raw: &str) -> Document {
        parse(raw, &VerseKey::parse(kjv(), "Gen 1:14").unwrap())
    }

    fn walk<'a>(nodes: &'a [Node], out: &mut Vec<&'a Node>) {
        for n in nodes {
            out.push(n);
            walk(n.children(), out);
        }
    }

    fn all(d: &Document) -> Vec<&Node> {
        let mut v = Vec::new();
        walk(&d.nodes, &mut v);
        v
    }

    fn targets(d: &Document) -> Vec<Option<&str>> {
        all(d)
            .into_iter()
            .filter_map(|n| match n {
                Node::Reference(r) => Some(r.target.as_deref()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn references_are_read_from_the_entry_verse() {
        let d = at(
            "<scripRef>8:22; 9:13</scripRef><br /><scripRef>15; 16-18</scripRef>\
                    <scripRef>Ps 8:3,4</scripRef><scripRef passage=\"Joh 1:1\">there</scripRef>",
        );
        assert!(d.warnings.is_empty(), "{:?}", d.warnings);
        assert_eq!(
            targets(&d),
            [
                Some("Gen.8.22 Gen.9.13"),
                Some("Gen.1.15-Gen.1.18"),
                Some("Ps.8.3-Ps.8.4"),
                Some("John.1.1"),
            ]
        );
    }

    #[test]
    fn neighbours_across_a_chapter_or_book_are_one_range() {
        let d = at(
            "<scripRef>Heb 6:20; 7:1</scripRef><scripRef>Gen 50; Ex 1</scripRef>\
                    <scripRef>Mal 4; Mt 1</scripRef>",
        );
        assert_eq!(
            targets(&d),
            [
                Some("Heb.6.20-Heb.7.1"),
                Some("Gen.50-Exod.1"),
                Some("Mal.4 Matt.1"),
            ]
        );
    }

    #[test]
    fn an_unreadable_reference_keeps_its_text() {
        let d = at("<scripRef>see above</scripRef><scripRef passage=\"nowhere\">x</scripRef>");
        assert_eq!(targets(&d), [None, None]);
        assert_eq!(text_runs(&d.nodes), "see abovex");
        assert!(matches!(&d.nodes[1], Node::Reference(r) if r.attrs[0].1 == "nowhere"));
    }

    #[test]
    fn text_that_looks_like_a_tag_stays_text() {
        let d = at("a <See definition 1497|,> <scripRef>15</scripRef> 2 < 3");
        assert_eq!(text_runs(&d.nodes), "a <See definition 1497|,> 15 2 < 3");
        assert_eq!(targets(&d), [Some("Gen.1.15")]);
        assert_eq!(d.warnings.len(), 2);
    }

    #[test]
    fn unclosed_elements_lose_nothing() {
        let d = at("a<br>b<BR></br><i>c <scripRef>15</scripRef>");
        assert_eq!(text_runs(&d.nodes), "abc 15");
        assert_eq!(targets(&d), [Some("Gen.1.15")]);
        assert_eq!(all(&d).iter().filter(|n| n.tag() == "lb").count(), 2);
        assert!(!d.warnings.is_empty());
    }

    #[test]
    fn elements_map_to_their_osis_form() {
        let d = at("<p><b>b</b><I>i</I><h2>head</h2><ul><li>x</li></ul>\
                    <table><tr><th>h</th><td>d</td></tr></table><note>n</note>\
                    <blockquote>q</blockquote><span>s</span><script>no</script><foo a='1'>f</foo></p>");
        assert!(d.warnings.is_empty(), "{:?}", d.warnings);
        let tags: Vec<&str> = all(&d)
            .into_iter()
            .map(Node::tag)
            .filter(|t| *t != "#text")
            .collect();
        assert_eq!(
            tags,
            [
                "p", "hi", "hi", "title", "list", "item", "table", "row", "cell", "hi", "cell",
                "note", "q", "foo"
            ]
        );
        assert_eq!(text_runs(&d.nodes), "biheadxhdnqsf");
    }

    #[test]
    fn named_entities_are_characters() {
        let d = at("f&uuml;r&nbsp;&mdash;&amp;&lt;b&gt; &nosuch; &uuml <scripRef passage=\"Joh&nbsp;1:1\">x</scripRef>");
        assert_eq!(
            text_runs(&d.nodes),
            "für\u{a0}\u{2014}&<b> &nosuch; &uuml x"
        );
        assert_eq!(targets(&d), [Some("John.1.1")]);
    }

    #[test]
    fn a_bare_number_in_an_introduction_is_a_chapter() {
        for verse in ["Gen 0:0", "Gen 1:0"] {
            let key = VerseKey::new(kjv(), "Gen", u32::from(verse == "Gen 1:0"), 0).unwrap();
            let d = parse("<scripRef>3</scripRef>", &key);
            let expected = if verse == "Gen 0:0" {
                "Gen.3"
            } else {
                "Gen.1.3"
            };
            assert_eq!(targets(&d), [Some(expected)], "{verse}");
        }
    }

    #[test]
    fn html_attributes_without_a_value_are_part_of_the_tag() {
        let d = at("<TABLE border><tr><td nowrap>cell</td></tr></TABLE> <see above>");
        assert_eq!(text_runs(&d.nodes), "cell <see above>");
    }

    #[test]
    fn unfinished_tags_are_read_once() {
        for unit in ["<a x=1", "<a ", "<a x=", "<a x=\"", "<a border"] {
            let raw = unit.repeat(50_000);
            let started = std::time::Instant::now();
            at(&raw);
            assert!(started.elapsed().as_secs() < 20, "{unit:?}");
        }
    }

    #[test]
    fn sync_marks_the_word_before_it() {
        let d = at(
            "God<sync type=\"Strongs\" value=\"H430\"/><sync type=\"morph\" value=\"V-AAI\"/>\
                    <sync type=\"Strongs\" value=\"H853\"/>",
        );
        let Node::Word(w) = &d.nodes[0] else {
            panic!("{:?}", d.nodes)
        };
        assert_eq!(w.strongs, ["H430", "H853"]);
        assert_eq!(w.morph, ["robinson:V-AAI"]);
        assert_eq!(d.nodes.len(), 1);
    }
}
