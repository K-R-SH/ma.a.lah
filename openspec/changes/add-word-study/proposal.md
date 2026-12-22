# Proposal

## Why

Original-language study is a main reason people use STEP. A user needs to tap a word and see what it means and how it is built. The Reader already carries each word's Strong's numbers, lemma and morphology codes (M2a); nothing shows them yet except the Study line.

## What Changes

- Tapping (or choosing with the keyboard) a word that has data opens a word panel beside the text, or a sheet in a narrow window.
- The panel shows the word's Strong's numbers, the headword and the lexicon entry of the chosen number (Lexicon tab).
- The Morphology tab expands the word's morphology codes into words: Greek (Robinson codes) with STEP's table, and Hebrew (the Open Scriptures codes the OSHB module uses) with STEP's Hebrew table.
- "Search G509" hands over to search once `add-search` is built.
- Strong's numbers in the lexicon text that point to other entries become links.

Out of scope: the Verses tab and "Add note" (M3, as in the screens table), interlinear display (`add-interlinear-view`), colouring words by grammar, vocabulary lists and frequency counts, other lexicons than the Strong's ones, translating the morphology text (English only), a lexicon browser.

Milestone: M2b.

## Capabilities

### New Capabilities
- `word-study`: Strong's data, lexicon entries and morphology for words in the text, and the panel that shows them.

### Modified Capabilities
- `chapter-reading`: a tap on a word was specified to do nothing until this change; it now opens word study.

## Impact

- Needs the lexicon entries as documents (`add-tei-parser`) and the morphology tables. The Strong's lexicons come with the app ([ADR 0009](/docs/adr/0009-ship-bsb-and-strongs-lexicons)). Morphology codes are expanded with STEP's own tables, as STEP does: `robinson_morphology.csv` from `step-core-data` (1,647 Greek codes, with plain-English descriptions) and the Hebrew table in `tos_morph.js`. A script turns them into compact files built into the app. This is data copied from STEP, so its BSD-3-Clause notice goes in `THIRD-PARTY-NOTICES.md`. It is not a SWORD module.
- `step-core`: a `study` area (Strong's numbers, lexicon lookup, morphology). `src-tauri`: two read-only commands. `app`: the word panel, word selection in the Reader.
- Uses the word annotations of the document model, which the Reader's view tree already carries.
- Docs: screens page, milestones page, architecture notes, `THIRD-PARTY-NOTICES.md`.
