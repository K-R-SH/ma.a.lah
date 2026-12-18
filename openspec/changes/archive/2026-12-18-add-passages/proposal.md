# Proposal

## Why

Readers, search results and cross-references all deal with sets of verses such as "John 3:16-18; Romans 1". Java JSword has several passage classes for this, and the port needs one clear behaviour that matches the reference.

## What Changes

- A passage type: a normalised set of verse keys from one versification.
- Parsing and printing of multi-range references.
- Set operations and ordered iteration.

Out of scope: reading text for a passage, mapping a passage across versifications beyond using the verse mapping, UI.

Milestone: M1.

## Capabilities

### New Capabilities
- `passages`: normalised sets of verses, built from references, with set operations and canonical iteration.

### Modified Capabilities

## Impact

- Part of the `jsword-rs` crate.
- Several Java classes (bitwise, ranged, distinct, rocket) collapse into one behaviour contract.
