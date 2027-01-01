# Design

## What STEP does, and what we take

STEP does not read the CrossWire Strong's modules. Its web app has its own lexicon files (`step-core-data/.../lexicon/`), and publishes the brief ones as TBESG and TBESH in `STEPBible/STEPBible-Data`. We use the published files. STEP's own files add Mounce's dictionary and translations, which are not ours to ship.

## Licences

| Part | Source | Licence | Plan |
| --- | --- | --- | --- |
| Greek gloss, headword, transliteration, senses | TBESG | CC BY 4.0 | use |
| Greek meanings marked (AS), 5,708 rows | Abbott-Smith | public domain | use |
| Greek meanings marked (ML), 2,305 rows | Middle Liddell through Perseus | STEP publishes under CC BY 4.0; Perseus's own files are CC BY-SA | use, credit Perseus |
| Hebrew gloss, headword, transliteration, senses | TBESH | CC BY 4.0 | use |
| Hebrew meanings | TBESH, "based on the Abridged BDB by Online Bible, © Larry Pierce" | the file says: **"Permission should be gained from Online Bible before these are applied in any project."** | **leave out** until the owner has that permission |

So a Hebrew STEP entry has the gloss, word, transliteration and senses, and below them the meaning from the installed Strong's Hebrew, named as such. The build script has one switch that includes the TBESH meanings; turning it on needs the permission recorded in `THIRD-PARTY-NOTICES.md`. The alternative, Open Scriptures' BDB (CC BY 4.0), is marked by its authors as unfinished and would need its own conversion; it is not part of this change.

## Data

`tools/lexicon/step_lexicon.py <STEPBible-Data checkout> crates/step-core/data` writes `lexicon-greek.json.gz` and `lexicon-hebrew.json.gz`, loaded on first use of the language. Raw STEP files are not committed (STEP's request).

For each base number (`G2424`): its senses in file order, each with the extended number (`G2424G`), gloss, headword, transliteration, part of speech and the meaning as runs (text, bold, italic, line break, verse reference). The source markup (`<b>`, `<i>`, `<BR />`, `<ref=…>`) is turned into runs; anything else is kept as text, and the script reports it. Senses with the same meaning text share one copy. The Hebrew prefix and suffix rows (H9000 and above) are left out.

## Which entry is shown

The modules tag base numbers, so every sense of the number is listed, the first open. `add-matched-morphology` can later pass the extended number and open that sense.

## Picker

A small select at the top of the Lexicon tab: "STEP Bible", then each installed lexicon whose conf says it is keyed by Strong's numbers for that language (`Feature=GreekDef` or `HebrewDef`), so devotionals and glossaries are not offered (issue #141). `Settings` gains `greekLexicon` and `hebrewLexicon` (a module id or `step`). A removed module falls back to `step`. A lexicon that lacks the number says so and offers the others; nothing is swapped silently.

For an upper-case headword module (AbbottSmithStrongs), a number key holds `@LINK <headword>`; the reader follows one link, never a chain.

The rest of the panel does not change with the picker: the headword and transliteration in the panel's left column come from the chosen lexicon, falling back as today (Open Scriptures for Hebrew headwords).

## Commands and types

```
get_lexicon_entry(number, source?)  -> LexiconEntry { …, source, senses?: Sense[] }
list_lexicons(language)             -> { id, name }[]
```

## Shared files

Three other M3 plans add to the word panel or the reader (display switches and grammar, notes with cross-references, view modes), besides the other word study changes here.

| File | Change here | Likely overlap |
| --- | --- | --- |
| `app/src/components/reader/WordPanel.tsx` | picker, senses, verse links | `add-word-popups`, notes ("Add note") |
| `crates/step-core/src/settings.rs`, `generated/Settings.ts` | two fields | grammar, search, view modes |
| `src-tauri/src/lib.rs`, `app/src/ipc/{api,tauri,types,fake}.ts` | one argument, one command | all |
| `crates/step-core/src/study/lexicon.rs` | source choice, `@LINK` | none expected |
| `THIRD-PARTY-NOTICES.md`, milestones, screens | entries | all |

## Mockup

Board `Word` has the Lexicon tab but **no board** has a picker or a list of senses. They were drawn on a separate canvas and approved by the owner (2026-12-28). Measured in a release build: the first Greek entry takes about 125 ms to unpack and the first Hebrew one about 12 ms; the data adds 1.55 MB to the app.

## Questions for review

Each has the answer the plan assumes.

1. Answered (owner, 2026-12-27): Hebrew meanings from TBESH are **left out** until Online Bible agrees.
2. STEP Bible is the **default** lexicon; Strong's stays in the picker and the app still ships it.
3. The full LSJ and BDB are **not** included.
