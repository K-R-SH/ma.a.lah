# Proposal

## Why

Original-language study is a main reason people use STEP. A user needs to tap a word and see what it means and how it is built.

## What Changes

- Tapping a word shows its Strong's number and lemma.
- The lexicon entry for a Strong's number is shown.
- Morphology codes are expanded into readable text.

Out of scope: interlinear display (see `add-interlinear-view`), colour coding by grammar, vocabulary lists and frequency counts.

Milestone: M2.

## Capabilities

### New Capabilities
- `word-study`: Strong's data, lexicon entries and morphology for words in the text.

### Modified Capabilities

## Impact

- Needs lexicon and morphology data. Whether it is bundled is an open question.
- Uses the word annotations from `add-document-model`.
