# Design

## Approach

- Two layers. `xml` is a tolerant parser for XML fragments with no dependency; `osis` turns its tree into typed nodes. ADR 0003 suggested `quick-xml`; a small parser of our own was chosen because the repair rules (below) need control that a streaming reader does not give, and verse text is short.
- On well-formed text `xml` gives what JDOM gives JSword: entities and character references decoded, CDATA kept as text, comments and processing instructions dropped, whitespace kept, `CRLF` turned into `LF`, attribute whitespace normalised.
- **Repairs, always with a warning:** an end tag closes open elements up to its match; an end tag that matches nothing is dropped; elements still open at the end are closed; a stray `<` or `&` stays as text. JSword instead strips tags when a parse fails, which loses structure. In BSB, 290 verses (list ends that belong to the previous verse) take this path. A verse has warnings exactly when a strict XML parser would reject it, and the golden test checks that this set equals JSword's.
- Like `OSISFilter`, a bare `<div>`, `</div>`, `</chapter>`, `<speech>` and `</speech>` become milestones first.
- Nodes: text, word (Strong's numbers, other lemma tokens and morphology as lists), verse, division, paragraph, line group, line (indent), heading, note, reference, quote (`who`, so words of Jesus), divine name, emphasis, transchange, variant (`rdg`, `rdgGrp`, `seg type="x-variant"`), table, row, cell, list, item, and `Unknown` for everything else. Attributes without a field stay in `attrs`, so nothing is lost.
- Milestoned elements (`<l sID/>`, `<lg eID/>`) stay milestones. Pairing them into containers is for the renderer, since a pair can cross verses.
- The tree serialises with serde as tagged JSON (`{"type":"word","strongs":[...],...}`); empty fields are left out.

## Checks

- `tools/golden/OsisDump.java` walks JSword's normalised OSIS (what `OSISFilter` returns) into a structure string: element names, sorted attribute names and text lengths, plus a hash of all text. The Rust tree produces the same string. 153,606 verses of 7 OSIS modules are compared; 292 verses that JSword repairs are checked only for warnings.
- An empty `lemma` or `morph` attribute on a word counts as absent on both sides, because the typed lists cannot tell the two apart.

## Not done

- ThML and GBF parsers (TSK is ThML, StrongsGreek is TEI): `Module::read_verse_doc` returns `Error::Unsupported` for them. Interlinear alignment is M3.
