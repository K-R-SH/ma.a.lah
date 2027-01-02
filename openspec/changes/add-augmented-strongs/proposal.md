# Proposal

## Why

Many Strong's numbers cover several meanings or people. STEP gives each its own letter: G2424G is Jesus, G2424I is Joshua. Bibles mostly tag only `G2424`, so the app opens the first meaning and in KJV Hebrews 4:8 says "Jesus" where the verse means Joshua. Only words that get matched morphology (BSB, and some of the KJV Old Testament) open the right one today. STEP solves this with a table of which verses use which letter, applied to every Bible with Strong's numbers. This is the "extra Strong's data" listed under M3.

## What Changes

- Build STEP's `augmented_strongs.txt` into the app and work out the letter of each number in each verse, as STEP does.
- Show the number with its letter (`G2424I`), and open that meaning in the word panel, quick lexicon, words in a verse, interlinear view and related verses, in every Bible with Strong's numbers.
- Count and search by the letter, so a Joshua word counts Joshua's verses. A number without a letter still finds them all.
- This replaces the sense taken from TAHOT and TAGNT. Matched morphology codes stay.

Out of scope: Bibles without Strong's numbers, the Deuterocanon (STEP leaves it out), splitting the Word search list by letter, changing the lexicon data.

Milestone: M3.

## Capabilities

### New Capabilities
- `augmented-strongs`

### Modified Capabilities
- `matched-morphology`: no longer gives the sense.

## Impact

- `step-core`: a data file (178 KB compressed), a lookup when verses are read and indexed.
- Search indexes are rebuilt once.
- `app`: the panel takes the letter from the word.
- Licence: the table is from STEP (BSD-3-Clause); add it to `THIRD-PARTY-NOTICES.md`.
