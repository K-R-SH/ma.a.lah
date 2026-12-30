# Design

Behaviour was read from STEPBible/step (`InterlinearMode.java`, `PassageOptionsValidationServiceImpl.java`, `JSwordPassageServiceImpl.java`, `default.xsl`, `passage.scss`) and STEPBible/jsword (`BookData.java`, `OSISUtil.diffToOsis`), branch `jsword-stepbible-2026Q1`. The live site and a local STEP were not run.

## One menu, two questions

STEP has one list: column, column with comparison, interleaved, interleaved with comparison, interlinear. That is a layout and a switch, so the app shows it that way.

| STEP | Here |
| --- | --- |
| Column view | Parallel, View: Normal |
| Column view with comparison | Parallel, View: Normal, Show differences |
| Interleaved | View: Interleaved |
| Interleaved with comparison | View: Interleaved, Show differences |
| Interlinear | View: Interlinear |

The Single and Parallel switch in the top bar stays: it says how many versions, and the View menu (Ark UI Menu) says how they are laid out. With one version, Interleaved and Show differences are dimmed and say why.

The address gains `view=interleaved|interlinear` and `diff=1`. `ReadingState` gains `view` and `differences`; a missing or unknown value is Normal and off.

## Interleaved

It is drawn from the parallel chapter the core already returns, so verse mapping is not done twice.

- One group per verse. Rows joined by a merged verse form one group (`3–4`).
- Each group has the verse number (when verse numbers are on), then one line per version with a version chip, each in its own direction and language. The other versions are in the quieter ink, as on the phone board of Parallel.
- A version with no verse there has no line. A version that lacks the book or cannot be read is named once above the text.
- Extra rows (verses only another version has) are their own group, so no text is dropped.
- Headings come from the first version and follow the Headings switch.
- All versions are shown whatever the window width, up to the same six. The version chips and **Add version** sit in one row above the text.
- Words stay tappable, and Study marks, red letters and grammar marks apply. STEP turns most of these off in stacked views; the app keeps them because its words stay words.

## Verse numbers

The word study change plans a verse-number menu (`VerseMenu`: words in this verse, related verses) for the Reader and Parallel, which notes and bookmarks share. The verse numbers of the interleaved groups open that same menu, for the first version's verse (a merged group has a number for each of its verses). No second menu is built. If the menu is not merged yet when this is coded, the numbers stay plain and whichever lands second connects them.

## Differences

STEP compares each verse with the first version, ignoring case and accents, with a character diff. It prints the result as lower-case text in an extra column (struck through for missing, underlined for added), and the words there cannot be tapped.

The app marks the text itself instead:

- A word that is not in the first version is underlined in the accent colour (`<ins>`).
- A word of the first version that is missing here is shown struck through, in quiet ink, where it would stand (`<del>`). It is not tappable.
- The first version is not marked. The text keeps its case, accents and punctuation.

Rules:

- `step-core` compares by word, not by character, with the same folding as search (`search::tokens`), so case, accents, Hebrew points and punctuation do not count. The diff is a longest common subsequence over the two word lists; no new crate. A small English word (`the`, `of`, `and` and eleven more) that is the only one kept between two differences is marked with them, so a reworded phrase reads as one. Over the whole BSB against the KJV, before grading, this leaves 14% fewer separate marked places and marks 46% of words instead of 43% (ASV: 6% fewer, 12.8% instead of 12.2%). git's Myers, patience and histogram methods were tried and changed far less.
- The unit is the cell: the verse, or the verses a merged cell covers, against the same verses of the first version. Headings, notes and verse numbers are not compared.
- Only versions in the first version's language are compared. The others are shown unmarked and their header says "Not compared: other language". When none can be compared, the switch is dimmed and says so (STEP refuses the view).
- Text of languages written without spaces is compared character by character.
- A verse of the first version that a version lacks altogether is not struck through word for word; the cell stays empty, as today.

A throwaway version of this comparison was run over the whole Bible (2026-12-28, its own word splitting, not `search::tokens`). Against the KJV, the ASV has 12% of its words marked as added and the BSB 43%; in 29% of BSB verses more than half the words are marked. The marks are sound for close translations and crowded for distant ones. About a tenth of the marked words also appear struck through in the same verse, mostly because they moved. Because case is ignored, `LORD` against `Lord` is not marked.

**Strong's numbers** grade the marks. They do not decide them: two renderings of one original word (`everlasting`, `eternal`) are still a difference in wording.

- When both versions tag their words, an added word whose number is on a struck word of the same cell is *reworded*: it gets a faint dotted underline, and one struck word with that number, the nearest, is not drawn (the first version shows it). So each added word stands for one missing word at most.
- The Greek article (G3588) and the Hebrew object marker (H853) are often tagged beside the word that matters. They count only for a word that has no other number.
- A comparison whose word table would pass 16 million cells (4,000 words a side) is skipped and left unmarked. No real verse comes near it.
- Every other added word keeps the full underline, and every other missing word stays struck through.
- In the whole-Bible test, the BSB's fully underlined words against the KJV fall from 43% to 10%.
- A module can carry wrong numbers. In the test ASV, `so` in John 3:16 has G2443 where the KJV has G3779, and 53% of the words it shares with the KJV carry no common number (BSB: 14%). When identical words mostly disagree, the numbers are ignored and the marks are plain. The threshold is **35%, judged per chapter**. Measured with the finished comparison over 1,189 chapters against the KJV: the BSB's chapters have 14.3% clashing words overall, a median of 15% and a maximum of 37.5% (one chapter is over the threshold and is shown plain); the test ASV has 53.3% overall and a median of 58%, so its numbers are ignored in 987 chapters and used in 202. A whole book would separate the two better, but costs reading the book to show one chapter.

This is not byte parity with STEP, so there are no Java goldens for it; the tests state the rules above.

While differences are shown, the Study lines are not drawn and the words stay tappable (less clutter). **Hide Study lines** in the View menu turns this off; it is the setting `differencesHideStudy`, on by default (owner, 2026-12-30).

The underline could be taken for the Study mark, which is also a line below a word. It is therefore a different weight and offset, and the two are compared in the screenshots of PR B. If they still read alike, a tint behind the word replaces the underline.

## Version reference

STEP's `XVRef` writes `(ESV: John 3:16)` on stacked lines and `(ESV)` without it. The switch **Version reference** in Settings (`versionReference`, off) does the same to the chip of each interleaved line. The reference is in that version's own numbering, so `Cell::Text` gains `reference` (chapter and verses). It has no effect in columns or interlinear (owner, 2026-12-27), and the Settings row says so.

## Comparing other versions of a verse

The inventory lists STEP's `AlternativeVersionsService` as "Compare other versions of a verse, keep (M3)". The code is something else: a hidden option (`altMeanings=true` in the address) that works only for the ESV and highlights phrases from a data file of alternative translations. It does not fit this change. Showing one verse in several versions is what Parallel and Interleaved already do. The proposal is to drop that item from M3 (open question 2).

## Screens

The UI design has no board for the View menu, the differences marks or a desktop interleaved view. The phone board of Parallel ("Both") is the model for the interleaved lines. A mockup was drawn for this review; boards are added with PR B. There is no mockup for right-to-left lines or the dimmed states.

## Shared files

The other M3 changes (reading options, notes and cross-references, word study, search) are likely to edit these too. Each addition is a separate field, prop or block.

- `crates/step-core/src/parallel.rs`, `view.rs` (a `Differs` mark and a `Removed` inline), `reading_state.rs`, `settings.rs`, `lib.rs`
- `src-tauri/src/lib.rs`
- `app/src/ipc/generated/`, `types.ts`, `api.ts`, `tauri.ts`, `fake.ts`
- `app/src/screens/Reader.tsx`, `Parallel.tsx`, `Settings.tsx`
- `app/src/components/reader/ReaderBar.tsx`, `ParallelGrid.tsx`, `ParallelCell.tsx`, `ChapterView.tsx`
- `VerseMenu` (from the word study change), reused for the interleaved verse numbers
- `app/src/lib/place.ts`, `app/src/styles/`
- `docs/content/docs/design/screens.mdx`, `vision/milestones.mdx`, `inventory/index.mdx`

Code this after `add-reading-options`: it reuses `ViewOptions`, the Headings switch and the grammar marks rather than adding a second set. `add-interlinear-view` comes after this change and uses its menu and reading state.

## Answered (owner approved the plan, 2026-12-28)

1. Differences are marked in the text, word by word, graded by Strong's numbers. STEP's difference column is not built.
2. "Compare other versions of a verse" is dropped from M3; the inventory page is updated with PR B.
3. Phone layouts of these views come in M4 with the other phone boards.

A synonym list or a model for the differences (word vectors, sparse encoders) is not planned. Either could be added on top later.
