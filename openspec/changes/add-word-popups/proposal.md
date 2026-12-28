# Proposal

## Why

STEP lets a reader glance at a word without opening the full panel, and see the words of a whole verse from its number. Both are on the M3 list, as is the Verses tab the word panel design already draws.

## What Changes

- **Quick lexicon:** a small popup with a word's gloss, form and meaning on hover, or on the first tap on touch screens. A switch turns it off.
- **Verse words:** from a verse number, the verse's original words with their counts in the book and the Bible.
- **Related verses:** verses that share the less common words of a verse.
- **Verses tab** in the word panel: the verses that have the chosen number.

Out of scope: related verses by meaning or by topic and translation tips (M5), comparing versions of a verse, notes and cross-references (their own change).

Milestone: M3. Depends on `add-step-lexicons` for glosses.

## Capabilities

### New Capabilities
- `quick-lexicon`
- `verse-vocabulary`

### Modified Capabilities
- `word-study`: a Verses tab.

## Impact

- `step-core`: verse words and related verses, on the search index.
- `src-tauri`: two commands.
- `app`: the reader, Parallel, word panel, Settings.
