# Design

## What the bundled lexicons contain

Read from the fixture modules (14 entries each) on 2026-12-22:

- **StrongsGreek** (zLD, TEI). An entry is a fragment: `<orth>ἀγάπη</orth><lb/>`, then `<orth type="writing">ajgavph</orth>` (the headword in an old Latin-letter encoding of Greek, a duplicate of the first `orth`), `<orth rend="bold" type="trans">agape</orth>`, `<pron rend="italic">{ag-ah'-pay}</pron>`, then `<def>…</def>` and a **closing `</entryFree>` with no opening tag**. The definition's text is wrapped across lines. Entry key `00026`; `read_entry("G26")` already finds it through the ported key normalisation.
- **StrongsHebrew** (RawLD, plain text, no markup). Entry key `00776`; text `776  'erets  eh'-rets`, a blank line, then the definition wrapped across lines. There is no Hebrew-letter headword in this module.
- **Neither marks cross-references.** "from 25;" and "see GREEK for 25" are plain text. (The module's own notes call the "see GREEK for" lines a way to "add links programmatically".) So the stub's promise of "references to other entries" in the tree cannot come from markup. Turning numbers into links is a display decision and belongs to `add-word-study`.
- Entry 00000 of each module is the module's introduction (`<lb/>` lines), not a word.

## Approach

**Typed nodes for what is used.** `osis::Node` gets `Entry` (`entryFree`), `Orth { kind, rend }`, `Pron { rend }`, `Def` and keeps `Lb` as whatever the parser already makes of `<lb/>`. Attributes the lexicons carry (`type`, `rend`) are fields; any other attribute stays in the generic attribute list the unknown node already has. A TEI element with no typed node remains `Unknown` with its name, attributes and children, as the requirement says. ADR 0003 (typed tree) is why these are not left as unknown nodes: callers should not match on element-name strings.

**A closing tag with no opener** is repaired by the parser's existing fragment-tolerance rules (which follow JSword; the stray end tag is dropped) and counted in `warnings`. The 14 StrongsGreek fixture entries all have this, so the golden test also proves the repair matches. An entry whose text is not well formed never fails to read: it gives a tree and a warning.

**`Module::read_entry_doc(key)`** is `osis::parse(read_entry(key))` for markup entries. For a plain-text lexicon the entry becomes a document of text nodes, one per line, with `Lb` between lines and the blank line kept as two `Lb`, so a caller can tell paragraphs. The decision to treat the text as plain or markup comes from the module's `SourceType` in the conf (`TEI`, `Plain`, or absent), not from sniffing the text, so a plain-text definition that contains `<` is not parsed as markup.

**Golden test.** JSword has no TEI filter, so the oracle is its OSIS filter run on the same entries: `tools/golden/OsisDump.java` is extended to dictionary modules (it dumps normalised structure and text, as it does for verses), the output goes to `tests/golden/fixtures`, and `golden_osis.rs` compares. The Rust tree after this change has typed nodes where JSword's has elements of the same name, so the dump function maps typed nodes back to names (it already does this for OSIS nodes).

## Decisions

- **No TEI parser of our own.** JSword has none either; parity with its behaviour is the goal, and the lexicons we ship need five elements.
- **Typed nodes only for elements a shipped module uses.** Others are added when a module needs them, as a small change.
- **Source type from the conf.** Sniffing would misread plain text.

## Risks

- **JSword's OSIS filter may drop or rename TEI elements** in ways the golden test only shows once the Java side runs. If it does, the typed nodes follow the Java output and any difference is listed in `tests/golden/CHANGES.md`, as for the verse goldens.
- **Other TEI lexicons** (not bundled) may use elements we keep as unknown. They still show their text; nothing is dropped.
