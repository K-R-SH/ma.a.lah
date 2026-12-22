# Proposal

## Why

Word study shows the lexicon entry of a Strong's number, and the bundled lexicons are SWORD dictionaries: StrongsGreek is TEI and StrongsHebrew is plain text. JSword has no TEI filter: it reads TEI with its OSIS filter, and so does `jsword-rs`'s parser today, which keeps TEI elements as unknown nodes. `Module::read_entry` returns only a string, so nothing reads an entry as a document yet.

M2b, first of three changes (`add-tei-parser`, then `add-word-study`, then `add-search`; see [design.md](design.md)).

## What Changes

- `Module::read_entry_doc(key)` returns a dictionary entry as a document tree, for TEI and for plain-text lexicons.
- The TEI elements that the lexicons use (`entryFree`, `orth`, `pron`, `def`, `lb`) become typed nodes. Every other TEI element stays an unknown node.
- A golden test against what JSword's OSIS filter makes of StrongsGreek entries.

Out of scope: a TEI filter of our own for elements no bundled lexicon uses, cross-reference links inside entries (the bundled lexicons mark none: see the design), ThML and GBF lexicons (`add-thml-parser`, `add-gbf-parser`), searching lexicons.

Milestone: M2b.

## Capabilities

### New Capabilities

### Modified Capabilities
- `document-model`: one added requirement, and one for plain-text entries (see the delta spec).

## Impact

- `jsword-rs` only (the LGPL crate): `osis.rs`, `sword.rs`, `tools/golden/OsisDump.java`, golden files.
- No change to the app. `add-word-study` is the first user.
