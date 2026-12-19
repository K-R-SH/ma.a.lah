# Proposal

## Why

Read the TEI markup used by lexicon modules such as StrongsGreek into the document tree, so a tapped word can show its lexicon entry. JSword has no TEI filter: it reads TEI with its OSIS filter, and so does `jsword-rs`'s parser today, which keeps TEI elements as unknown nodes. The work is to expose entries as a document and to model the common TEI elements.

M2b slice 4: tap a word to see its Strong's number and lexicon entry. Moved from `add-document-model` (tasks 1.8 to 1.10).

## What Changes

- TEI entries in the dictionary readers become document-tree nodes
- Golden test against JSword's OSIS filter output on StrongsGreek entries (extend `OsisDump.java` to lexicon modules)
- `Module::read_entry_doc` for TEI and plain lexicons

Out of scope: anything not listed above.

Milestone: M2b.

## Capabilities

### New Capabilities

### Modified Capabilities
- `document-model`: one added requirement (see the delta spec).

## Impact

- Part of the `jsword-rs` crate (or CI, for `add-golden-tests-in-ci`).
- Only a stub: a proposal, one delta spec and tasks; no `design.md` yet.
