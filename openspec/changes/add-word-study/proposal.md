# Proposal

## Why

Original-language study is a main reason people use STEP. A user needs to tap a word and see what it means and how it is built.

## What Changes

- Tapping a word shows its Strong's number and lemma.
- The lexicon entry for a Strong's number is shown.
- Morphology codes are expanded into readable text.

Out of scope: interlinear display (see `add-interlinear-view`), colour coding by grammar, vocabulary lists and frequency counts.

Milestone: M2b.

## Capabilities

### New Capabilities
- `word-study`: Strong's data, lexicon entries and morphology for words in the text.

### Modified Capabilities

## Impact

- Needs lexicon and morphology data. The Strong's lexicons come with the app ([ADR 0009](/docs/adr/0009-ship-bsb-and-strongs-lexicons)). Morphology codes are expanded with STEP's own table, as STEP does: `robinson_morphology.csv` from `step-core-data` (1,647 Greek codes, with plain-English descriptions) and the Hebrew table in `tos_morph.js`. A script turns them into a compact file built into the app. This is data copied from STEP, so its BSD-3-Clause notice goes in `THIRD-PARTY-NOTICES.md`. It is not a SWORD module.
- Uses the word annotations from `add-document-model`.
