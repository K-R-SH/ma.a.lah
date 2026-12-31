# Proposal

## Why

Interlinear display shows a text word by word with what stands behind each word: the original word, or the matching words of other versions. STEP offers it and the M3 milestone lists it.

## What Changes

- An **Interlinear** view in the View menu (from `add-view-modes`). The words of the first version are in their own order, each a column.
- Under each word: the matching words of each other version, found by Strong's number in the same verse, as STEP does.
- Lines the user can switch on under each word: **Original word** and **Transliteration** (from the lexicons chosen in the word panel) and **Grammar code** (from the module). So it works with one version too.

Out of scope: editing the alignment, alignment for versions without Strong's numbers, an English gloss line (it needs STEP's lexicons from the word study change, and gets its own task then), STEP's vocabulary lines in other languages, accent and vowel switches, notes in this view, phone layout (M4), printing.

Milestone: M3.

## Capabilities

### New Capabilities
- `interlinear-view`: word-by-word display of a text and what stands behind each word.

### Modified Capabilities
- `app-settings`: the chosen interlinear lines are kept.

## Impact

- `step-core`: a new `interlinear` module (alignment), read through the existing module, versification and lexicon code. No Tauri dependency.
- `app`: a new interlinear component, the View menu, generated types and the fake `Api`.
- Depends on `add-view-modes`.
- Java goldens for the alignment (ADR 0006).
