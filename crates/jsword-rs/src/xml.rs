//! A tolerant parser for XML fragments, the first layer under the OSIS document tree.
//!
//! Verse text in a SWORD module is a piece of a larger document: it may close elements that an
//! earlier verse opened, or leave elements open for the next verse. Java JSword wraps the
//! text in a dummy root and, when that fails to parse, strips tags until it does. This parser
//! never fails. On well-formed text it gives the same tree as a standard XML parser (JDOM in
//! JSword): entities and character references decoded, CDATA kept as text, comments and
//! processing instructions dropped, whitespace kept, attribute values normalised. On anything
//! else it repairs the text and records a [`Warning`]:
//!
//! - an end tag that matches an open ancestor closes the elements in between;
//! - an end tag that matches nothing is dropped;
//! - elements still open at the end are closed;
//! - a `<` that does not start a tag, and an `&` that does not start a known reference, stay
//!   as text;
//! - an attribute without a quoted value takes the bare word (or an empty string).
//!
//! JSword's repair strips tags and so loses structure, so the two differ on malformed text by
//! design. A verse produces warnings exactly when a strict XML parser would reject it.

use serde::{Deserialize, Serialize};

/// A node of the generic tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Xml {
    Text(String),
    Element(Element),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Xml>,
}

/// A problem found and repaired while parsing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Warning {
    /// Byte offset in the text given to the parser.
    pub offset: usize,
    pub message: String,
}

/// The parsed fragment.
#[derive(Debug, Clone, PartialEq)]
pub struct Fragment {
    pub nodes: Vec<Xml>,
    pub warnings: Vec<Warning>,
}

fn is_name_start(c: char) -> bool {
    c == '_' || c == ':' || c.is_alphabetic()
}

fn is_name_char(c: char) -> bool {
    is_name_start(c)
        || c.is_ascii_digit()
        || c == '-'
        || c == '.'
        || c.is_numeric()
        || c == '\u{b7}'
}

/// The characters XML 1.0 allows.
fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    warnings: Vec<Warning>,
}

impl<'a> Parser<'a> {
    fn warn(&mut self, offset: usize, message: impl Into<String>) {
        self.warnings.push(Warning {
            offset,
            message: message.into(),
        });
    }

    fn rest(&self) -> &'a str {
        self.src.get(self.pos..).unwrap_or_default()
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if matches!(c, ' ' | '\t' | '\n' | '\r') {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
    }

    fn name(&mut self) -> Option<&'a str> {
        let rest = self.rest();
        let mut chars = rest.char_indices();
        match chars.next() {
            Some((_, c)) if is_name_start(c) => {}
            _ => return None,
        }
        let mut end = rest.len();
        for (i, c) in chars {
            if !is_name_char(c) {
                end = i;
                break;
            }
        }
        self.pos += end;
        rest.get(..end)
    }

    /// Decode the reference after an `&` (which `pos` is on). Returns the text to add.
    fn reference(&mut self) -> String {
        let start = self.pos;
        let rest = self.rest();
        debug_assert!(rest.starts_with('&'));
        // Bytes, as the twelfth one may be inside a character.
        if let Some(semi) = rest.bytes().take(12).position(|b| b == b';') {
            let body = rest.get(1..semi).unwrap_or_default();
            let decoded = match body {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "amp" => Some('&'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => {
                    if let Some(hex) = body.strip_prefix("#x").or_else(|| body.strip_prefix("#X")) {
                        u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
                    } else if let Some(dec) = body.strip_prefix('#') {
                        dec.parse::<u32>().ok().and_then(char::from_u32)
                    } else {
                        None
                    }
                }
            };
            match decoded {
                Some(c) if is_xml_char(c) => {
                    self.pos += semi + 1;
                    return c.to_string();
                }
                Some(_) => {
                    self.warn(
                        start,
                        format!("character reference &{body}; is not allowed in XML"),
                    );
                    self.pos += semi + 1;
                    return " ".to_string();
                }
                None => {
                    self.warn(start, format!("unknown or malformed reference &{body};"));
                }
            }
        } else {
            self.warn(start, "a bare '&' is not a reference");
        }
        self.pos += 1;
        "&".to_string()
    }

    /// Text up to the next `<`, references decoded. Characters XML does not allow become spaces.
    fn text(&mut self, out: &mut String) {
        loop {
            let rest = self.rest();
            let Some(c) = rest.chars().next() else { return };
            match c {
                '<' => return,
                '&' => {
                    let s = self.reference();
                    out.push_str(&s);
                }
                _ => {
                    if !is_xml_char(c) {
                        let at = self.pos;
                        self.warn(
                            at,
                            format!("character U+{:04X} is not allowed in XML", c as u32),
                        );
                        out.push(' ');
                    } else if c == '\r' {
                        // XML turns CRLF and a lone CR into LF.
                        out.push('\n');
                        if rest.starts_with("\r\n") {
                            self.pos += 1;
                        }
                    } else {
                        out.push(c);
                    }
                    self.pos += c.len_utf8();
                }
            }
        }
    }

    /// An attribute value, quoted or bare, normalised as an XML parser does for CDATA values.
    fn attr_value(&mut self) -> String {
        let at = self.pos;
        let mut out = String::new();
        match self.peek() {
            Some(q @ ('"' | '\'')) => {
                self.pos += 1;
                loop {
                    let Some(c) = self.peek() else {
                        self.warn(at, "unterminated attribute value");
                        break;
                    };
                    if c == q {
                        self.pos += 1;
                        break;
                    }
                    match c {
                        '&' => {
                            let s = self.reference();
                            out.push_str(&s);
                        }
                        '<' => {
                            self.warn(self.pos, "'<' in an attribute value");
                            out.push('<');
                            self.pos += 1;
                        }
                        '\t' | '\n' | '\r' => {
                            if self.rest().starts_with("\r\n") {
                                self.pos += 1;
                            }
                            out.push(' ');
                            self.pos += 1;
                        }
                        _ => {
                            if is_xml_char(c) {
                                out.push(c);
                            } else {
                                self.warn(
                                    self.pos,
                                    format!("character U+{:04X} is not allowed in XML", c as u32),
                                );
                                out.push(' ');
                            }
                            self.pos += c.len_utf8();
                        }
                    }
                }
            }
            _ => {
                self.warn(at, "attribute value without quotes");
                while let Some(c) = self.peek() {
                    if c.is_whitespace() || c == '>' || self.rest().starts_with("/>") {
                        break;
                    }
                    out.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
        out
    }

    /// Parse a start tag after `<name`. Returns the attributes and whether the tag was empty (`/>`).
    fn tag_rest(&mut self, name: &str) -> (Vec<(String, String)>, bool) {
        let start = self.pos;
        let mut attrs: Vec<(String, String)> = Vec::new();
        loop {
            let before = self.pos;
            self.skip_ws();
            let had_space = self.pos > before;
            let rest = self.rest();
            if rest.is_empty() {
                self.warn(start, format!("the tag <{name}> is cut off"));
                return (attrs, false);
            }
            if rest.starts_with("/>") {
                self.pos += 2;
                return (attrs, true);
            }
            if rest.starts_with('>') {
                self.pos += 1;
                return (attrs, false);
            }
            if rest.starts_with('<') {
                self.warn(self.pos, format!("the tag <{name}> is not closed with '>'"));
                return (attrs, false);
            }
            if !had_space && !attrs.is_empty() {
                self.warn(self.pos, "attributes must be separated by white space");
            }
            let at = self.pos;
            match self.name() {
                Some(key) => {
                    let key = key.to_string();
                    self.skip_ws();
                    let value = if self.peek() == Some('=') {
                        self.pos += 1;
                        self.skip_ws();
                        self.attr_value()
                    } else {
                        self.warn(at, format!("attribute {key} has no value"));
                        String::new()
                    };
                    if attrs.iter().any(|(k, _)| *k == key) {
                        self.warn(at, format!("attribute {key} appears twice"));
                    } else {
                        attrs.push((key, value));
                    }
                }
                None => {
                    // Something we cannot read as an attribute: skip one character.
                    let Some(c) = self.peek() else {
                        return (attrs, false);
                    };
                    self.warn(at, format!("unexpected '{c}' in the tag <{name}>"));
                    self.pos += c.len_utf8();
                }
            }
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one pass over the input, as in JSword's SAX handler; splitting it would hide the state it shares"
    )]
    fn parse(&mut self) -> Vec<Xml> {
        // Open elements, with the byte offset where each started.
        let mut stack: Vec<(Element, usize)> = Vec::new();
        let mut roots: Vec<Xml> = Vec::new();

        // Text runs merge, as in a DOM builder, unless a comment, processing instruction or
        // CDATA section sits between them: those split the run there too.
        let mut barrier = false;

        fn add(
            stack: &mut [(Element, usize)],
            roots: &mut Vec<Xml>,
            node: Xml,
            barrier: &mut bool,
        ) {
            let list = match stack.last_mut() {
                Some((e, _)) => &mut e.children,
                None => roots,
            };
            if let Xml::Text(t) = &node {
                if !*barrier {
                    if let Some(Xml::Text(prev)) = list.last_mut() {
                        prev.push_str(t);
                        return;
                    }
                }
            }
            *barrier = false;
            list.push(node);
        }

        fn close(stack: &mut Vec<(Element, usize)>, roots: &mut Vec<Xml>) {
            if let Some((e, _)) = stack.pop() {
                let mut no_barrier = false;
                add(stack, roots, Xml::Element(e), &mut no_barrier);
            }
        }

        while self.pos < self.src.len() {
            let rest = self.rest();
            if !rest.starts_with('<') {
                let mut t = String::new();
                self.text(&mut t);
                if !t.is_empty() {
                    add(&mut stack, &mut roots, Xml::Text(t), &mut barrier);
                }
                continue;
            }
            let at = self.pos;
            if let Some(after) = rest.strip_prefix("<!--") {
                match after.find("-->") {
                    Some(i) => {
                        self.pos += 4 + i + 3;
                        barrier = true;
                    }
                    None => {
                        self.warn(at, "comment is not closed");
                        self.pos = self.src.len();
                    }
                }
            } else if let Some(after) = rest.strip_prefix("<![CDATA[") {
                match after.split_once("]]>") {
                    Some((t, _)) => {
                        let i = t.len();
                        barrier = true;
                        add(
                            &mut stack,
                            &mut roots,
                            Xml::Text(t.to_string()),
                            &mut barrier,
                        );
                        barrier = true;
                        self.pos += 9 + i + 3;
                    }
                    None => {
                        self.warn(at, "CDATA section is not closed");
                        barrier = true;
                        add(
                            &mut stack,
                            &mut roots,
                            Xml::Text(after.to_string()),
                            &mut barrier,
                        );
                        self.pos = self.src.len();
                    }
                }
            } else if rest.starts_with("<?") {
                match rest.find("?>") {
                    Some(i) => {
                        self.pos += i + 2;
                        barrier = true;
                    }
                    None => {
                        self.warn(at, "processing instruction is not closed");
                        self.pos = self.src.len();
                    }
                }
            } else if rest.starts_with("<!") {
                self.warn(at, "declarations are not allowed in a fragment");
                match rest.find('>') {
                    Some(i) => self.pos += i + 1,
                    None => self.pos = self.src.len(),
                }
            } else if rest.starts_with("</") {
                self.pos += 2;
                match self.name().map(str::to_string) {
                    Some(name) => {
                        self.skip_ws();
                        if self.peek() == Some('>') {
                            self.pos += 1;
                        } else {
                            self.warn(at, format!("the end tag </{name}> is not closed with '>'"));
                            if let Some(i) = self.rest().find('>') {
                                self.pos += i + 1;
                            }
                        }
                        match stack.iter().rposition(|(e, _)| e.name == name) {
                            Some(i) => {
                                while stack.len() > i + 1 {
                                    let Some((e, started)) = stack.last() else {
                                        break;
                                    };
                                    let msg =
                                        format!("element <{}> is closed by </{name}>", e.name);
                                    let started = *started;
                                    self.warn(started, msg);
                                    close(&mut stack, &mut roots);
                                }
                                close(&mut stack, &mut roots);
                            }
                            None => self.warn(at, format!("end tag </{name}> has no start tag")),
                        }
                    }
                    None => {
                        self.warn(at, "'</' does not start an end tag");
                        add(
                            &mut stack,
                            &mut roots,
                            Xml::Text("</".to_string()),
                            &mut barrier,
                        );
                    }
                }
            } else {
                self.pos += 1;
                match self.name().map(str::to_string) {
                    Some(name) => {
                        let (attrs, empty) = self.tag_rest(&name);
                        let el = Element {
                            name,
                            attrs,
                            children: Vec::new(),
                        };
                        if empty {
                            add(&mut stack, &mut roots, Xml::Element(el), &mut barrier);
                        } else {
                            stack.push((el, at));
                        }
                    }
                    None => {
                        self.warn(at, "'<' does not start a tag");
                        add(
                            &mut stack,
                            &mut roots,
                            Xml::Text("<".to_string()),
                            &mut barrier,
                        );
                    }
                }
            }
        }
        while let Some((e, started)) = stack.last() {
            let msg = format!("element <{}> is never closed", e.name);
            let started = *started;
            self.warn(started, msg);
            close(&mut stack, &mut roots);
        }
        roots
    }
}

/// Parse a fragment. This never fails: see the module notes for how problems are repaired.
pub fn parse_fragment(text: &str) -> Fragment {
    let mut p = Parser {
        src: text,
        pos: 0,
        warnings: Vec::new(),
    };
    let nodes = p.parse();
    Fragment {
        nodes,
        warnings: p.warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn el(name: &str, attrs: &[(&str, &str)], children: Vec<Xml>) -> Xml {
        Xml::Element(Element {
            name: name.into(),
            attrs: attrs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            children,
        })
    }

    fn t(s: &str) -> Xml {
        Xml::Text(s.into())
    }

    #[test]
    fn an_ampersand_before_a_character_of_several_bytes_stays_text() {
        let f = parse_fragment("a & bcdefghij\u{e8} z");
        assert_eq!(f.nodes, [Xml::Text("a & bcdefghij\u{e8} z".into())]);
    }

    #[test]
    fn well_formed_has_no_warnings() {
        let f = parse_fragment(
            "a <w lemma=\"x y\" morph='m'>b &amp; &#x41;&#66;</w><l sID=\"1\"/> <!-- c --><?pi?>d",
        );
        assert!(f.warnings.is_empty(), "{:?}", f.warnings);
        assert_eq!(
            f.nodes,
            vec![
                t("a "),
                el("w", &[("lemma", "x y"), ("morph", "m")], vec![t("b & AB")]),
                el("l", &[("sID", "1")], vec![]),
                t(" "),
                t("d"),
            ]
        );
    }

    #[test]
    fn attribute_whitespace_and_cdata() {
        let f = parse_fragment("<a x=\"1\n2\t3\"><![CDATA[<b>&]]></a>");
        assert!(f.warnings.is_empty());
        assert_eq!(f.nodes, vec![el("a", &[("x", "1 2 3")], vec![t("<b>&")])]);
    }

    #[test]
    fn crlf_becomes_lf() {
        let f = parse_fragment("a\r\nb\rc");
        assert_eq!(f.nodes, vec![t("a\nb\nc")]);
    }

    #[test]
    fn unclosed_element_is_closed_with_a_warning() {
        let f = parse_fragment("<p>one <hi>two");
        assert_eq!(
            f.nodes,
            vec![el("p", &[], vec![t("one "), el("hi", &[], vec![t("two")])])]
        );
        assert_eq!(f.warnings.len(), 2);
    }

    #[test]
    fn stray_end_tag_is_dropped() {
        let f = parse_fragment("a</item> </list>b");
        assert_eq!(f.nodes, vec![t("a b")]);
        assert_eq!(f.warnings.len(), 2);
    }

    #[test]
    fn end_tag_closes_inner_elements() {
        let f = parse_fragment("<p><hi>a</p>b");
        assert_eq!(
            f.nodes,
            vec![el("p", &[], vec![el("hi", &[], vec![t("a")])]), t("b")]
        );
        assert_eq!(f.warnings.len(), 1);
    }

    #[test]
    fn bad_entities_and_stray_brackets_stay_text() {
        let f = parse_fragment("a & b &nbsp; <3 <w x=1>c</w>");
        assert_eq!(
            f.nodes,
            vec![t("a & b &nbsp; <3 "), el("w", &[("x", "1")], vec![t("c")])]
        );
        assert!(f.warnings.len() >= 4);
    }

    #[test]
    fn broken_tags_never_panic() {
        for s in [
            "<",
            "<a",
            "<a x",
            "<a x=",
            "<a x=\"",
            "</",
            "</a",
            "<!--",
            "<![CDATA[",
            "&",
            "&#",
            "&#xZ;",
            "<a b='c' d>",
            "\u{0}",
        ] {
            let f = parse_fragment(s);
            assert!(!f.warnings.is_empty(), "{s:?} should warn");
        }
    }
}
