# Design

Behaviour was read from STEPBible/step: `interlinear.xsl`, `InterlinearProviderImpl.java`, `MultiInterlinearProviderImpl.java` and `view_menu_passage.js`.

## What is shown

```
For          God          so           loved        the world
γάρ          θεός         οὕτω         ἀγαπάω       κόσμος       <- original word
gar          theos        houtō        agapaō       kosmos       <- transliteration
For          God          so           loved        the world    <- ASV
```

- The first version gives the columns, in its own order. The app says so under the version chips.
- Text between tagged words stays, as columns with nothing under them. Punctuation joins the word before it. Nothing is dropped.
- Each verse starts on its own line with its number (STEP forces this). The number opens the same `VerseMenu` as the Reader (see `add-view-modes`).
- A Hebrew first version runs right to left; every line keeps its own direction and language.
- Headings follow the Headings switch (STEP leaves them out here). Notes are left out, as in STEP.
- Red letters, Study marks and grammar marks apply to the first line.
- The first line's word opens the word study. The lines under it are plain text.

## Alignment

A port of STEP's rule, in `step-core`, so the front end only draws.

1. Map each verse of the first version into each other version (`map_verse`, as Parallel does).
2. List that version's tagged words by Strong's number and verse.
3. For each number of a word, take the next unused word with that number. Several numbers give several words; a word split over several places joins them with ", ".
4. Numbers STEP ignores (`H0000`, and `H9xxx` and `H0413` beside other numbers) are ignored.
5. `H0853` and `H0854` are never matched, in any version. Translations show "[the]" for them, and STEP's short list of common words ("[to be]", "[that]", ...) fills the ones with no match.
6. No match leaves the place blank.
7. A word tagged with no text (an original word a translation does not render) counts in the matching. In the first version it has no column and takes no match, as on STEP's page.
8. Where a Hebrew psalm title is a verse of its own, it is matched with the title that a translation keeps in its verse 1.
9. Where a text has variant readings, all count in the matching, as in STEP; the first version's line shows the first reading.
10. Untagged words before a matched word of another version come with it, as in STEP. STEP also carries the punctuation before them; that stays with the word before here.

STEP then fills remaining blanks with the gloss or an alternative number from its own lexicon. That waits for the word study change, which brings those lexicons; until then the place stays blank.

The test ASV module carries many wrong numbers (see `add-view-modes`), so its words under a KJV column would often be missing or wrong. The view does not correct a module; when a version's numbers disagree this much with the first one's, its chip says so.

Java goldens record STEP's words for chosen verses of the test modules, including a renumbered psalm and an Old Testament verse with prefixes. How many places are filled on the full KJV, BSB, ASV and a tagged Greek and Hebrew text is measured and put in the PR.

## Lines under a word

| Line | From | Default |
| --- | --- | --- |
| Original word | headword from the Strong's lexicon chosen in the word panel | on |
| Transliteration | the same entry | on |
| Grammar code | the word's `morph` codes | off |

They are checkboxes in the View menu, kept as `interlinearLines` in the settings. A line with no source is left out and the menu says why. A Hebrew word has what the chosen Hebrew lexicon gives: the BDB glosses have the Hebrew headword and no transliteration, so that line is left out with them. An original word is a dictionary form, not the form in the text; the line's label says "Dictionary form". To see the text's own forms, add a Greek or Hebrew Bible as a version.

## When it cannot be shown

- The first version has no Strong's numbers: Interlinear is dimmed and says so.
- Another version has none: its chip says "No word data" and it has no line.
- Greek-tagged against Hebrew-tagged Old Testament texts (the Septuagint): numbers do not meet, so the places are blank, and a note says why. STEP hides the view for this mix.

## Size

Psalm 119 in three versions is several thousand columns. The plan is plain DOM with `content-visibility` per verse; if it misses the current Reader test limits, verses are drawn as they come into view.

## Screens

The UI design has no interlinear board. A mockup was drawn for this review; boards are added with PR D. There is no mockup for Hebrew or for the dimmed states.

## Shared files

- `crates/step-core/src/lib.rs`, new `interlinear.rs`, `settings.rs`, `study/` (a lookup of many numbers at once)
- `src-tauri/src/lib.rs`
- `app/src/ipc/generated/`, `types.ts`, `api.ts`, `tauri.ts`, `fake.ts`
- `app/src/screens/Reader.tsx`, `Parallel.tsx`; `components/reader/ReaderBar.tsx`; new `InterlinearView.tsx`
- `app/src/styles/`
- `docs/content/docs/design/screens.mdx`, `vision/milestones.mdx`, `domain/document-model.mdx`

The word study change also edits `study/`; whichever lands second rebases.

## Answered (owner approved the plan, 2026-12-28)

1. The dictionary form, transliteration and grammar code lines are included.
2. The English gloss line waits for STEP's lexicons.

## Measured (PR C)

Verses match STEP's own code on the fixture chapters (176 verses; `interlinear_golden.rs`). On the complete modules, the words under the columns were compared with STEP's matching verse by verse. Verses that differ:

| Columns over | Books | Differ |
| --- | --- | --- |
| TR over KJV | Matthew, John, Romans, Revelation | 31 of 2,787 |
| KJV over TR | the same | 3 of 2,787 |
| BSB over KJV | the same | 25 of 2,787 |
| KJV over ASV | those four, Genesis, Exodus, Isaiah | 43 of 6,421 |
| BSB over KJV | Genesis, Exodus, Isaiah | 2 of 4,038 |
| OSHB over KJV | Psalms | 2 of 2,527 |
| KJV over OSHB | Psalms | 0 of 2,461 |
| BSB over KJV | Psalms | 118 of 2,461, mostly titles, which get words here and none in the recording |
| KJV over BSB | those four, Genesis, Exodus, Isaiah, Psalms | 1,118 of 9,286, mostly because STEP drops numbers that start with 9 |

The TR differences are mostly second readings. For KJV over BSB, STEP skips any `strong:H9…` number when a word has more than one, which also catches ordinary ones such as H935. With that corrected in a local copy of STEP, 189 verses differ.

| Columns | Chapters | Filled |
| --- | --- | --- |
| KJV | Genesis | ASV 88%, BSB 98% |
| BSB | Genesis | KJV 91% |
| TR | John | KJV 91%, BSB 81% |
| OSHB | Genesis | KJV 91%, BSB 97% |

The ASV module is flagged as carrying doubtful numbers in all 50 chapters of Genesis. The core builds Psalm 119 in three versions in about 0.37 s (release build), lexicon lines included.

## BSB alignments (checked, not used)

The [Clear-Bible](https://github.com/Clear-Bible/Alignments) BSB text matches our module: 98% of the verses of Genesis, the Psalms, Matthew, John and Romans have the same words (the rest are mostly psalm titles, which it leaves out, and spellings). The Hebrew and SBLGNT alignments are 59 MB as published and 5 MB compressed. They tie English words to words of the original text, not to Strong's numbers, so matching other versions would need more data besides. The owner decided "Not for now" (2026-12-30).
