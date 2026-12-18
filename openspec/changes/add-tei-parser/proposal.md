# Proposal

## Why

Read the TEI markup used by lexicon modules such as StrongsGreek into the document tree, so a tapped word can show its lexicon entry.

M2 slice 4: tap a word to see its Strong's number and lexicon entry. Moved from `add-document-model` (tasks 1.8 to 1.10).

## What Changes

- TEI entries in the dictionary readers become document-tree nodes
- Golden test against JSword on StrongsGreek and StrongsHebrew entries
- `Module::read_entry_doc` for TEI and plain lexicons

Out of scope: anything not listed above.

Milestone: M2.

## Capabilities

### New Capabilities
- To be written when the change starts.

### Modified Capabilities

## Impact

- Part of the `jsword-rs` crate (or CI, for `add-golden-tests-in-ci`).
- Only a stub: no `design.md` or spec yet.
