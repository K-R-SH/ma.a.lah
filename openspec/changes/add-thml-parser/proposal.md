# Proposal

## Why

The Treasury of Scripture Knowledge (TSK), the source of the cross-reference panel, is marked up in ThML, which the library cannot read yet.

## What Changes

- ThML text becomes the same document tree as OSIS, with scripture references as reference nodes.
- `Module::read_verse_doc` accepts ThML modules.
- Reference parsing can take a verse as its context, as TSK writes `22; 2:19`.
- A golden test against JSword on TSK.

Out of scope: GBF, ThML lexicons and general books, and showing commentaries.

Milestone: M3.

## Capabilities

### New Capabilities

### Modified Capabilities
- `document-model`: ThML parsing (see the delta spec).

## Impact

- The `jsword-rs` crate only. Needed by `add-study-tools`.
