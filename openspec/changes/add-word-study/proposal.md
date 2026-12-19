# Proposal

## Why

Original-language study is a main reason people use STEP. A user needs to tap a word and see what it means and how it is built.

## What Changes

- Tapping a word shows its Strong's number and lemma.
- The lexicon entry for a Strong's number is shown.
- Morphology codes are expanded into readable text.

Out of scope: interlinear display (see `add-interlinear-view`), colour coding by grammar, vocabulary lists and frequency counts.

Milestone: M2b. The morphology requirement (`Readable morphology` in the delta spec) is built in M3, with morphology display and colouring, as the [screens table](/docs/design/screens) says. The rest is M2b.

## Capabilities

### New Capabilities
- `word-study`: Strong's data, lexicon entries and morphology for words in the text.

### Modified Capabilities

## Impact

- Needs lexicon and morphology data. The Strong's lexicons come with the app ([ADR 0009](/docs/adr/0009-ship-bsb-and-strongs-lexicons)). Whether the morphology data is bundled is still open.
- Uses the word annotations from `add-document-model`.
