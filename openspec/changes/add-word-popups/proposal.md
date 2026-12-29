# Proposal

## Why

STEP lets a reader glance at a word without opening the full panel, and see the words of a whole verse from its number. Both are on the M3 list, as is the Verses tab the word panel design already draws.

## What Changes

- **Quick lexicon:** a small popup with a word's gloss, form and meaning on hover, or on the first tap on touch screens. A switch turns it off.
- **Verse words:** from a verse number, the verse's original words with their counts in the book and the Bible.
- **Related verses:** two lists, as STEP has: verses close in **meaning** (a ready-made list from STEP) and verses that share the less common words of a verse (**vocabulary**).
- **Verses tab** in the word panel: the verses that have the chosen number.

Out of scope: searching by meaning on the Search screen (the owner plans a sentence transformer for it later; it needs its own change), related verses by topic and translation tips (M5), comparing versions of a verse, notes and cross-references (their own change).

Milestone: M3. Depends on `add-step-lexicons` for glosses.

## Capabilities

### New Capabilities
- `quick-lexicon`
- `verse-vocabulary`

### Modified Capabilities
- `word-study`: a Verses tab.

## Impact

- `step-core`: verse words and related verses, on the search index; the meaning list as built-in data (about 5.5 MB).
- `src-tauri`: two commands.
- `app`: the reader, Parallel, word panel, Settings.
