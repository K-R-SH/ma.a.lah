# Proposal

## Why

Verse text in modules is markup (OSIS, ThML, GBF). STEP turns it into HTML with about 5,000 lines of XSLT, which has no practical Rust equivalent. The port needs a typed tree that the UI can render and test without XSLT. See ADR 0003.

## What Changes

- A typed document tree for verse content, serialisable to JSON.
- An OSIS parser that builds the tree, tolerant of fragments.
- Word annotations (Strong's numbers, lemma, morphology) kept on word nodes.

Out of scope: ThML and GBF parsers (M3), rendering in React, interlinear alignment (M3), search tokenizing.

Milestone: M1.

## Capabilities

### New Capabilities
- `document-model`: the typed tree for verse content and the OSIS parser that produces it.

### Modified Capabilities

## Impact

- Part of the `jsword-rs` crate.
- Golden structural data recorded from Java JSword's normalised OSIS.
- Later: the React renderer consumes the JSON form.
