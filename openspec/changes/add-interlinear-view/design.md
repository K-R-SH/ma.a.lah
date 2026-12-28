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
5. For translations in the Old Testament, `H0853` and `H0854` show "[the]", and STEP's short list of common words ("[to be]", "[that]", ...) fills the ones with no match.
6. No match leaves the place blank.

STEP then fills remaining blanks with the gloss or an alternative number from its own lexicon. That waits for the word study change, which brings those lexicons; until then the place stays blank.

The test ASV module carries many wrong numbers (see `add-view-modes`), so its words under a KJV column would often be missing or wrong. The view does not correct a module; when a version's numbers disagree this much with the first one's, its chip says so.

Java goldens record STEP's words for chosen verses of the test modules, including a renumbered psalm and an Old Testament verse with prefixes. How many places are filled on the full KJV, BSB, ASV and a tagged Greek and Hebrew text is measured and put in the PR.

## Lines under a word

| Line | From | Default |
| --- | --- | --- |
| Original word | headword of the installed Strong's lexicon | on |
| Transliteration | the same entry | on |
| Grammar code | the word's `morph` codes | off |

They are checkboxes in the View menu, kept as `interlinearLines` in the settings. A line with no source is left out and the menu says why. The Hebrew lexicon has no Hebrew letters, so a Hebrew word has a transliteration and no original word until STEP's lexicons arrive. An original word is a dictionary form, not the form in the text; the line's label says "Dictionary form". To see the text's own forms, add a Greek or Hebrew Bible as a version.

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

## Still to test

Human-made word alignments exist for the BSB against its Hebrew and Greek sources ([Clear-Bible/Alignments](https://github.com/Clear-Bible/Alignments), CC BY 4.0). Before PR C, check how well their BSB text matches our module and what they add to the app's size, then decide whether the BSB uses them instead of matching by Strong's number. No alignment model is planned in the app.
