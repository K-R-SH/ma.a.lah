# Proposal

## Why

The word panel shows only the CrossWire Strong's dictionaries. STEP shows its own lexicons, built on Abbott-Smith for Greek, with a one-word gloss, separate senses and linked verse references. The owner chose on 2026-12-22 to add them in M3, with a picker.

## What Changes

- **STEP's brief lexicons** (TBESG for Greek, TBESH for Hebrew, from STEPBible-Data) built into the app.
- **A lexicon picker** in the word panel: STEP Bible or any installed Strong's lexicon, remembered for each language. STEP Bible is the default.
- **Senses:** a number with several senses or people (G2424 Jesus and Joshua) lists each.
- **Verse references** in an entry open that verse.
- **Other installed lexicons** work in the picker, including ones that file the entry under the headword and point to it with `@LINK` (Abbott-Smith).

Out of scope: the full LSJ (TFLSJ, 24 MB) and a full BDB, translated lexicons, editing entries, and STEP's Mounce definitions (not licensed for us).

Milestone: M3.

## Capabilities

### New Capabilities
- `step-lexicons`: STEP's glosses, headwords, senses and definitions for a Strong's number.

### Modified Capabilities
- `word-study`: a lexicon picker and verse links in an entry.

## Impact

- `step-core`: a `study/step_lexicon` area with a data file, one new setting, `@LINK` in the lexicon reader.
- `src-tauri`: `get_lexicon_entry` takes a source.
- `app`: the word panel.
- Data: about 8 MB of source text, about 1.5 to 2.2 MB compressed in the app (TBESG 1.4 MB and TBESH 0.7 MB measured as text). CC BY 4.0, with one exception for Hebrew meanings (see design, "Licences").
- Docs: milestones, screens, third-party notices.
