# Design

Read from `STEPBible/step` at `64fb815f`: `view_quick_lexicon.js`, `step.util.js` (`_addSubjectAndRelatedWordsPopup`), `JSwordStrongNumberHelper.java`, `JSwordRelatedVersesServiceImpl.java` and `SemanticRelatedVersesServiceImpl.java`.

## Quick lexicon

STEP shows it on hover after a pause; on a touch screen the first tap shows it and the second opens the full entry. Both are on by default.

- **Mouse:** hover a word that has data, with Study marks on, for 300 ms. A click still opens the panel.
- **Touch:** the first tap shows the popup; tapping the same word again, or "More" in the popup, opens the panel. **This changes today's one tap.** With the switch off, one tap opens the panel as now.
- **Keyboard:** focus on a word shows it after the same pause; Enter opens the panel; Escape closes the popup.
- With the panel already open, a tap changes the panel directly and no popup shows.
- **Content:** gloss, original word, transliteration, number, the first line of the meaning, verse count, the parsing line, and "More". A word with several numbers lists each with its gloss.
- While it is open, words with the same and related numbers are marked, as when the panel is open.
- It never covers the word it is about, can be moved into with the pointer and closes with Escape (WCAG 1.4.13). Built on Ark UI's Popover or Hover Card.
- Setting `quickLexicon`, default on.

## Verse words

Choosing a verse number (click, tap or Enter) opens a popover (a sheet on a narrow window) with one row per distinct number in the verse, in verse order: gloss, transliteration and original word, "in <book>" and "in the Bible" verse counts. A row opens the word panel; a count opens a Strong's search, over the book or the whole Bible. STEP opens it on hover; here it needs a choice, so reading with the mouse does not set it off.

A Bible without Strong's numbers offers no word list; its verse menu has "Related verses" (by meaning) only. **The words come from the Bible on show**; STEP takes them from a fixed tagged Bible, which we cannot count on being installed.

**The verse number will also be where notes and cross-references start.** There should be one verse menu: this change adds it (`VerseMenu`) with "Words in this verse" and "Related verses", and other changes add rows. Whichever lands first creates the component.

## Related verses

STEP offers "meaning | vocabulary", meaning first. Both are here (owner, 2026-12-29). They show on the Search screen as "Verses related to John 3:16", with a switch between the two.

**Meaning.** STEP ships the output of a similarity model: `step-core/src/main/resources/com/tyndalehouse/step/core/data/create/related-verses/bible_semantic_export_minified.json`, 31,087 verses with 100 others each, in NRSV numbering (37 MB; about 5.5 MB packed as verse indexes). A script in `tools/` packs it into `step-core`, with STEP's BSD-3 notice. No model runs in the app. The verse and the list are mapped between the Bible's numbering and NRSV; verses the Bible lacks are left out. STEP merges the list into one passage, so the results are in Bible order. It needs no Strong's numbers and no search index, so every Bible offers it.

The owner plans to use another sentence transformer later. The script therefore reads plain JSON, a reference and its list, so that another model's output can replace STEP's file.

**Vocabulary.** STEP's rule: take the verse's numbers, drop those found in 200 or more verses, search for the rest, keep the verses that match at least twice (two numbers, or one that the verse asked about has twice), show the best 50. The verse itself is left out. It runs on the Bible's search index (BM25, ties in Bible order) and shows on the Search screen as "Verses related to John 3:16". An index still building says so. It needs a Bible with Strong's numbers.

## Verses tab

The word panel's third tab (board `Word`): the verses with the chosen number in the Bible the word was tapped in, 20 at a time, using the existing `search` command.

## Commands and types

```
get_verse_words(module, place)     -> { words: { number, gloss?, headword?, transliteration?, morph?, inBook, inBible }[], indexState }
get_related_verses(module, place, by: "meaning" | "vocabulary")  -> SearchResults
```

**As built (core).** `get_verse_words` and `get_related_verses` are in `step-core` (`Search::verse_words`, `related_by_meaning`, `related_by_vocabulary`); the app commands come with the verse menu. The meaning list adds 5.7 MB. The comparison with STEP's recorded results (task 3.1) has not been made.

## Shared files

| File | Change here | Likely overlap |
| --- | --- | --- |
| `ChapterView.tsx`, `ParallelCell.tsx`, `ds/Scripture.tsx` | hover, verse number as a button | grammar, notes, view modes, interlinear |
| `words.ts`, `wordStudy.tsx` | popup before the panel | grammar, interlinear |
| `WordPanel.tsx` | Verses tab | `add-step-lexicons`, notes |
| `Settings.tsx`, `settings.rs` | one switch | grammar, search, view modes |
| `Search.tsx`, `lib/search.ts` | related verses results | search improvements, `add-word-search` |
| `src-tauri/src/lib.rs`, `app/src/ipc/*` | two commands | all |

## Mockup

`Word` and `Word-Phone` cover the Verses tab's place only. There are **no boards** for the quick popup, the verse words table, the verse menu or related verses. They are drawn and approved first.

## Risks

- A verse number that is a button adds many tab stops; verse numbers join the text's one-stop keyboard movement.
- Psalm 119 is already slow to render in tests with a button per word; measure before and after.

## Questions for review

1. On touch, the first tap shows the popup and the second opens the panel (**as STEP**; the switch restores one tap).
2. Verse words open on **click or tap**, not hover.
