# Proposal

## Why

Interlinear display shows the original text with its translation, word by word. It is one of the most complex parts of STEP's rendering (about 2,000 lines of XSLT), so it is its own change.

## What Changes

- An interlinear view of a passage aligning original-language words with the translation.

Out of scope: editing alignment, interlinear for modules without word data, printing.

Milestone: M3.

## Capabilities

### New Capabilities
- `interlinear-view`: word-by-word display of original text and translation.

### Modified Capabilities

## Impact

- Depends on `add-word-study` and the word annotations in the document model.
- The hardest rendering rule set in the port.
