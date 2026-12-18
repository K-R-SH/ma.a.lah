# Proposal

## Why

Read the ThML markup used by commentaries such as TSK into the document tree, for cross-references and notes.

M3: cross-references and notes. Moves up to M2 if TSK is needed for the word-study slice.

## What Changes

- ThML elements map to the document tree nodes (scripture references become reference nodes)
- Golden test against JSword on TSK
- `Module::read_verse_doc` accepts ThML modules

Out of scope: anything not listed above.

Milestone: M3.

## Capabilities

### New Capabilities

### Modified Capabilities
- `document-model`: one added requirement (see the delta spec).

## Impact

- Part of the `jsword-rs` crate (or CI, for `add-golden-tests-in-ci`).
- Only a stub: a proposal, one delta spec and tasks; no `design.md` yet.
