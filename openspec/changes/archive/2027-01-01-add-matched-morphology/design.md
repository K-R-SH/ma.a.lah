# Design

## Data

`tools/morphology/matched.py <STEPBible-Data checkout> crates/step-core/data` writes, for each verse in KJV numbering, each base number with its one code, or nothing where the codes differ, and the extended number where that is single. A trial build over TAHOT and TAGNT: 31,219 verses; 353,968 verse-and-number pairs have one code and 17,519 (under 5%) have several; 1,810 codes.

- TAHOT joins the parts of a word with `/`; each part keeps its own number and code, with the language letter put back. Prefix and suffix numbers (H9000 and above) are dropped.
- TAGNT codes are Robinson codes. Both sets are expanded by the tables already in the app; the build fails if a code has no expansion, and lists it.
- References are already in English numbering. A Bible with another numbering is mapped with `jsword_rs::mapping::map_verse`.

As built: 357,955 verse-and-number pairs have one code and 17,764 have several; 1,813 codes; the file adds 1.0 MB. "The build fails" is a test in `step-core` that expands every code in the data. A matched word carries `matched` (number, code, extended number) beside `morph`. A heading that is part of the text, such as a psalm's title in the BSB and KJV, takes the codes STEP's texts file under verse 0 of its chapter. Other headings are left alone.

**Cost (task 1.5).** The first chapter read unpacks the table, about 40 ms once; a chapter read after that takes 1 to 3 ms longer (release build, BSB). The app grows by the 1.0 MB file.

**Panel (task 1.4).** The word button carries what was matched. Each number's tab shows its own code. The grammar marks of `add-reading-options` are not built yet, so there was nothing to check there.

## Which Bibles

A fixed list in `step-core`, by module id: **BSB**, and **KJV** for Old Testament words without a code. ASV is left off: CrossWire's ASV has wrong numbers on words (Ps 119:107 "am" carries H3068), so it would show confident wrong grammar. A module's own code always wins. Another Bible is added only after its numbers are checked.

In the trial for issue #116, the share of tagged words and phrases that get exactly one code was, for the BSB, 93.7% (OT) and 80.9% (NT); in the KJV New Testament, which has its own codes, 94% of the answers were identical to them. The Old Testament has not been checked this way; task 1.3 does it against OSHB.

**Against OSHB (task 1.3).** Of 252,004 verse-and-number pairs that both have, the code is the same letter for letter in 68.9%. Most differences are two ways of writing the same thing: STEP gives proper names a gender where OSHB does not, writes some particles and suffixed forms with other letters, and states feminine or masculine where OSHB says "both". With those set aside, 91.4% agree. The rest are real differences of analysis, such as adjective against noun, or one state against another. The app shows STEP's answer and names STEP Bible. OSHB was read through CrossWire's `OSHB` module; the comparison is not kept in the repository.

## Where it shows

`view.rs` fills a word's `morph` with the matched code and marks it `matched`. The panel, the grammar marks of `add-reading-options`, the parsing line and interlinear then work unchanged. The Morphology tab says "From the Hebrew text" or "From the Greek text" and names STEP Bible. The extended number is passed to the lexicon to open that sense.

A phrase with several numbers takes each number's code on its own tab, as tagged words do now.

## Shared files

| File | Change here | Likely overlap |
| --- | --- | --- |
| `crates/step-core/src/view.rs`, `parallel.rs` | fill and flag `morph` | grammar, interlinear, view modes |
| `WordPanel.tsx` | one note | `add-step-lexicons`, `add-word-popups` |
| `generated/`, `fake.ts` | one field | all |

## Questions for review

1. The list is **BSB and KJV (Old Testament)**.
2. It is **always on**, with the note; there is no switch.
