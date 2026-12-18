# Proposal

## Why

Read GBF (a non-XML markup used by some older modules) into the document tree.

Deferred: none of the chosen test modules use GBF. Start when a module on the list needs it.

## What Changes

- GBF tokenizer (GBF is not XML)
- Map GBF to the document tree nodes
- Golden test against JSword on a GBF module

Out of scope: anything not listed above.

Milestone: Deferred.

## Capabilities

### New Capabilities

### Modified Capabilities
- `document-model`: one added requirement (see the delta spec).

## Impact

- Part of the `jsword-rs` crate (or CI, for `add-golden-tests-in-ci`).
- Only a stub: a proposal, one delta spec and tasks; no `design.md` yet.
