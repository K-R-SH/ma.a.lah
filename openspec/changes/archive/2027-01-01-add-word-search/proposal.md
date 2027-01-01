# Proposal

## Why

To search for a Greek or Hebrew word today, the reader has to know its Strong's number. STEP suggests words while the reader types an English meaning, a transliteration, a word in its own script or a name. The owner put this in M3 (2026-12-26).

## What Changes

- A **Word** tab on the Search screen with **English, Hebrew and Greek**, and suggestions while typing.
- English finds words by their **meaning**; Hebrew and Greek find them by **transliteration, original script or number**; names are listed with what they are (person, place).
- Each suggestion shows the transliteration, how many verses have it, its gloss and its **forms**, which can be chosen one by one.
- The results list the verses with **any** of the chosen numbers, and offer the **related words**.

Out of scope: STEP's advanced searches (M5), searching by grammatical form, searching inside definitions, spelling correction, suggestions for text searches, references in this box.

Milestone: M3. Depends on `add-search-improvements`; shares data work with `add-step-lexicons` but does not need it first.

## Capabilities

### New Capabilities
- `word-search`: search by meaning, original word or name.
- `search-suggestions`: the list offered while typing.

## Impact

- `step-core`: a `words` area with a data file and a matcher; "any of" for number searches.
- `src-tauri`: `suggest_words`.
- `app`: the Search screen.
- Data: a word list from STEP's lexicon files (BSD-3), about 1 MB compressed.
