# Proposal

## Why

The BSB, which the app ships, has Strong's numbers but no morphology codes, so it shows no parsing and no grammar colours. STEPBible-Data's tagged Hebrew and Greek texts have a code on every word, and the code can often be found by verse and number (issue #116).

## What Changes

- For chosen translations, show a word's morphology when **every** occurrence of its number in that verse of the Hebrew or Greek text has the same code. Otherwise show nothing.
- Say that it comes from the Hebrew or Greek text, not from the translation.
- The same data gives STEP's extended number, which opens the right sense in the lexicon (G2424 Jesus or Joshua).

Out of scope: guessing between codes, aligning words, any Bible not on the list, morphology of Hebrew prefixes and suffixes (the BSB does not tag them).

Milestone: M3.

## Capabilities

### New Capabilities
- `matched-morphology`

## Impact

- `step-core`: a data file and one lookup when a chapter is read.
- `app`: a note in the Morphology tab.
- Data: from TAHOT and TAGNT (CC BY 4.0), 4.9 MB, 1.1 MB compressed (measured 2026-12-27).
