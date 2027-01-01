# Design

Read from `STEPBible/step` at `64fb815f`: `SuggestionServiceImpl`, `AncientLanguageSuggestionServiceImpl`, `OriginalWordSuggestionServiceImpl`, `search_selection.js`, and the owner's screenshot of "tov" under the Hebrew tab.

## Data

`tools/lexicon/words.py <STEPBible/step checkout> crates/step-core/data` writes `words.tsv.gz`: for each number its original word, transliteration, gloss, English words (`@Translations`), type (word, verb, man, woman, place and so on), forms (`@STEP_DetailLexicalTag`, with STEP's reason: "named", "meaning", "in Greek") and frequency. Related numbers stay in `related-strongs.json`. No definitions are copied, so Mounce's text is not involved. TBESG and TBESH do not carry the forms or the English words, which is why this reads STEP's repository (BSD-3, as `related-strongs.json` already does).

Extended numbers (H2896A, H2896B) are folded into their base number, since that is what Bibles tag; their glosses are kept as senses. Names that share a number but not a gloss stay separate rows, marked as sharing it.

## The screen

A fourth kind of search beside Words, Phrase and Strong's (a fifth once Subject lands), named **Word**, with a second control English, Hebrew, Greek as in STEP. The field is a combobox (Ark UI): suggestions open under it, arrows move, Enter chooses, Escape closes. Scope and Bibles work as in other searches.

A row reads as STEP's: *tov* etc. · 564 verses · pleasant · 4 forms. The original word is shown beside the transliteration (STEP puts it in a tooltip). "Forms" opens the forms with checkboxes, all ticked.

Counts are **verses in the chosen Bible** from its index, so they agree with the word panel. STEP counts occurrences, so numbers differ from the screenshot. Without an index or Strong's data the count is left out.

## Matching

- **English:** words of the gloss and of the English words that start with what was typed, English stemming as in the subject search. Hebrew and Greek words are listed under their own headings, names under "Names".
- **Hebrew and Greek:** original script (unaccented and unpointed), a Strong's number, or a transliteration. Transliterations are loose, as STEP's: case, dots, apostrophes and vowel marks are ignored, and STEP's equivalent spellings match (v and b, w and v, ch, kh and h, ts, tz and z, ph and f, k and q, doubled letters). The rules are ported from `adaptTransliterationForQuerying`, with a list of inputs and outputs recorded from the Java as tests.
- Order: exact matches first, then by frequency. At most 10 rows, with "Show more".
- At least two characters for English, one for Hebrew or Greek script.

## Searching

`SearchQuery` in Strong's mode gains `match: all | any` (default all, so today's rule holds). Choosing a suggestion searches its ticked numbers with `any`. The address is `/search?mode=word&lang=he&q=H2896+H2895`, so Back and links work. Above the results: the word, its gloss, and **Related words** as buttons that search that word instead. Marking and sort work as for Strong's.

A name with Hebrew and Greek forms (Jesus, David) is one row per STEP's grouping, searching all of them. Two people who share a number (two men called Abiel) cannot be told apart in a tagged Bible; the row says so in its description instead of pretending.

## Suggestions elsewhere

Only the Word tab suggests. When a Words search finds nothing and what was typed matches an original word or name, the empty result offers it.

## Commands and types

```
suggest_words(text, language, module, limit) -> { groups: { kind, rows: { numbers, forms, original, transliteration, gloss, type, verses? }[] }[], more }
get_word(number, gloss?, module)       -> the row with the verses of each form, and the related words
SearchQuery                            += match: "all" | "any"
```

## Shared files

| File | Change here | Likely overlap |
| --- | --- | --- |
| `app/src/screens/Search.tsx`, `lib/search.ts`, `components/search/*` | tab, combobox, address | `add-search-improvements` (heavy), `add-word-popups` |
| `crates/step-core/src/search/{mod,query}.rs` | `match` | `add-search-improvements` |
| `src-tauri/src/lib.rs`, `app/src/ipc/*`, `fakeSearch.ts` | one command, one field | all |
| `THIRD-PARTY-NOTICES.md`, help, screens, milestones | entries | all |

Code starts after the search improvements' several-Bibles and sort work is merged.

## Mockup

The boards are on the word study canvas the owner approved: suggestions while typing, search by
English meaning, results with forms and related words, the messages, and the phone.

## Questions for review

1. A **Word tab** with English, Hebrew, Greek, not suggestions in the Words box.
2. Counts are **verses in the chosen Bible**, not occurrences.
