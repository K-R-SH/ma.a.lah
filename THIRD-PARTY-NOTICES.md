# Licences in this repository

| Part | Licence | File |
|---|---|---|
| Everything not named below (app, `step-core`, docs, tools) | MIT-0 | [LICENSE](LICENSE) |
| `crates/jsword-rs`, including its `data/` folder | LGPL-2.1-or-later | [crates/jsword-rs/LICENSE](crates/jsword-rs/LICENSE), [NOTICE](crates/jsword-rs/NOTICE) |
| Anything copied from STEP | BSD-3-Clause | below |
| `crates/step-core/data/morphology-greek.json` and `morphology-hebrew.json` (STEP Bible's morphology tables, reformatted) | CC BY 4.0 | [below](#stepbible-data) |
| `crates/step-core/data/lexicon-greek.json.gz` and `lexicon-hebrew.json.gz` (STEP Bible's brief lexicons, reformatted) | CC BY 4.0 | [below](#stepbible-lexicons) |
| `crates/step-core/data/morphology-oshm.json` (Open Scriptures Hebrew Morphology, reformatted) | CC BY 4.0 | [below](#open-scriptures-hebrew-morphology) |

## jsword-rs

`jsword-rs` is a Rust port of [JSword](https://github.com/STEPBible/jsword) (LGPL-2.1-or-later) and keeps that licence. An application that uses it as a library can have any licence, but a shipped build carries the LGPL's conditions for this crate: give the recipient the crate's source and let them replace it with a modified version.

## STEP

[STEP](https://github.com/STEPBible/step) is BSD-3-Clause. What this repository copies from it:

- The list of very common Strong's numbers that do not light up every place they stand (`suppressHighlight` in `step.util.js`), and those that light nothing (`blacklistedStrongs` in `step.passage.js`), in `app/src/components/reader/highlight.ts`.
- The related numbers and stop words of STEP's lexicon files, as `crates/step-core/data/related-strongs.json`. `tools/lexicon/related_words.py` keeps each number and its related numbers, without the stop words.
- The words of STEP's lexicon files (originals, transliterations, glosses, English words, kinds, frequencies and forms, no definitions), as `crates/step-core/data/words.tsv.gz`. `tools/lexicon/words.py` makes it.
- The loose transliteration of the Word search (`adaptTransliterationForQuerying` and the Hebrew and Greek spelling rules), in `crates/step-core/src/study/words/translit.rs`. Its test cases are what STEP's Java gives.
- The tables of Old Testament passages used in the New Testament, Old Testament parallels and the Harmony of the Gospels (`ot_in_nt_refs.json`, `ot_parallel.json`, `gospel_harmony.json`), as `crates/step-core/data/passage-tables.json`. `tools/passages/build.py` rewrites the references in one form, leaves out the quotation column and corrects one reference.
- The `getAnyKey` method of `StringConversionUtils` and the language tests of `JSwordUtils`, in the stand-ins under `tools/golden/step-stubs/` that the golden recorder compiles STEP's interlinear classes against.
- STEP's bracketed words for common Hebrew words in the interlinear view (`MultiInterlinearProviderImpl`), in `crates/step-core/src/interlinear.rs`.

- STEP's table of augmented Strong's numbers (`augmented_strongs.txt`), which says which meaning a number has in each verse, as `crates/step-core/data/augmented-strongs.json.gz`. `tools/lexicon/augmented.py` keeps each number's default letter and the verses that use another. Its rules are those of `StrongAugmentationServiceImpl` and of `ZVerseBackendDStrong` in STEPBible/jsword, in `crates/step-core/src/study/augmented.rs`; `tools/golden/AugmentDump.java` records what STEP's Java gives.

- The list of verses related by meaning, the output of STEP's similarity model (`bible_semantic_export_minified.json`), as `crates/step-core/data/related-meaning.bin.gz`. `tools/related/build.py` packs the same lists into a smaller form.

- Nave's Topical Bible (Orville J. Nave, 1896, public domain) as STEP prepared it (`nave.txt`), as `crates/step-core/data/nave.tsv.gz`. `tools/subjects/build.py` keeps each topic, subheading, reference and "see also", rewrites the references in one form and leaves out a line with neither.

The design tokens (colours, fonts) follow STEP's look; they are values, not copied files.

STEP's copyright notice and licence:

> BSD 3-Clause License
>
> Copyright (c) 2012, STEPBible
> All rights reserved.
>
> Redistribution and use in source and binary forms, with or without
> modification, are permitted provided that the following conditions are met:
>
> 1. Redistributions of source code must retain the above copyright notice, this
>    list of conditions and the following disclaimer.
>
> 2. Redistributions in binary form must reproduce the above copyright notice,
>    this list of conditions and the following disclaimer in the documentation
>    and/or other materials provided with the distribution.
>
> 3. Neither the name of the copyright holder nor the names of its
>    contributors may be used to endorse or promote products derived from
>    this software without specific prior written permission.
>
> THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
> AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
> IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
> DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
> FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
> DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
> SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
> CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
> OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
> OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

## STEPBible-Data

The tables that explain morphology codes in the word panel are made from TEGMC, "Translators Expansion of Greek Morphology Codes" (`crates/step-core/data/morphology-greek.json`), and TEHMC, "Translators Expansion of Hebrew Morphology Codes" (`morphology-hebrew.json`), both published in [STEPBible-Data](https://github.com/STEPBible/STEPBible-Data). The data is by [STEP Bible](https://www.stepbible.org) (Tyndale House, Cambridge) and is licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Source: <https://github.com/STEPBible/STEPBible-Data>.

**Changes.** `tools/morphology/build.py` turns the source text file into JSON. It keeps the code, the labelled fields, the one-line summary and the sentence of each full morphology code, and leaves out the example sentences, the text after the last record and the double quotes that enclose some sentences, and it collapses white space. Fields that TEHMC writes inside another field (`Stem=Qal (hence Action=Simple; Voice=Active)`) are written as fields of their own. The words STEP writes in capitals to stress them are shown in bold and in lower case by the app. Nothing else is edited. STEP asks that its files are not reposted, so the raw file is not in this repository: the script reads a checkout of STEPBible-Data.

The grammar shown for a Bible that has no codes of its own (`crates/step-core/data/matched-morphology.json.gz`) is made from STEP Bible's amalgamated texts, TAHOT ("Translators Amalgamated Hebrew OT") and TAGNT ("Translators Amalgamated Greek NT"), from the same repository, by the same authors and under the same licence, CC BY 4.0.

**Changes.** `tools/morphology/matched.py` keeps, for each verse and Strong's number, only the morphology code and the extended Strong's number that every such word in the verse shares. The words of the texts, their translations and everything else are left out.

## STEPBible lexicons

`crates/step-core/data/lexicon-greek.json.gz` and `lexicon-hebrew.json.gz` are made from TBESG and TBESH, "Translators Brief lexicon of Extended Strongs" for Greek and Hebrew, published in [STEPBible-Data](https://github.com/STEPBible/STEPBible-Data). The data is by [STEP Bible](https://www.stepbible.org), based on work at Tyndale House, Cambridge, and is licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Source: <https://github.com/STEPBible/STEPBible-Data>.

The Greek definitions STEP marks (AS) are from G. Abbott-Smith, *A Manual Greek Lexicon of the New Testament* (public domain), corrected and adapted by Tyndale House scholars. Those marked (ML) are from the *Middle Liddell* lexicon, from the [Perseus Digital Library](http://www.perseus.tufts.edu), Tufts University.

TBESH's Hebrew definitions are Abridged BDB by Online Bible (© Larry Pierce), and the file says that permission must be gained from Online Bible before they are used in a project. **They are not included.**

**Changes.** `tools/lexicon/step_lexicon.py` turns the source files into JSON. For each number it keeps the extended number, gloss, word, transliteration, part of speech and, for Greek, the definition, with its markup turned into runs of text, bold, italic, line breaks and verse references. Markup with no counterpart is dropped and its text kept, and the `__` that STEP writes before a numbered sense is removed. The Hebrew prefix and suffix entries are left out. Nothing is reworded. STEP asks that its files are not reposted, so the raw files are not in this repository.

## Open Scriptures Hebrew Morphology

For the Hebrew and Aramaic codes that STEP Bible's table lacks, the word panel uses the descriptions in `parsing/Oshm.xml` of the [Open Scriptures Hebrew Bible Project](https://github.com/openscriptures/morphhb), licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). CrossWire's `OSHM` module is made from the same file.

**Changes.** `tools/morphology/build.py` splits each entry into one description for each part of its code, leaves out the language name and collapses white space. The result is `crates/step-core/data/morphology-oshm.json`.

## Open Scriptures Hebrew Lexicon

The Hebrew and Aramaic words that head a Hebrew entry in the word panel are from `HebrewStrong.xml` of the [Open Scriptures Hebrew Lexicon](https://github.com/openscriptures/HebrewLexicon), licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

**Changes.** `tools/morphology/build.py` keeps only each Strong's number and its headword. The result is `crates/step-core/data/headwords-hebrew.json`.

## Verb form numbers

The stems and forms behind the KJV's verb numbers (`TH8804`) are from the [Open Scriptures Hebrew Bible](https://github.com/openscriptures/morphhb), licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

**Changes.** `tools/morphology/verb_numbers.py` matches the numbers tagged in CrossWire's `KJV` module to the verbs of the Hebrew text, and keeps only each number with its stem and form (`crates/step-core/data/morphology-verbs.json`). No text of either source is in the result.

## OpenDyslexic

The dyslexia-friendly font is [OpenDyslexic](https://opendyslexic.org/), Copyright (c) 2019 Abbie Gonzalez, with Reserved Font Name OpenDyslexic, under the [SIL Open Font License 1.1](https://openfontlicense.org/). The app takes its files from the `@fontsource/opendyslexic` package and ships them unchanged.

## SWORD modules

Four complete modules come with the app ([ADR 0009](docs/content/docs/adr/0009-ship-bsb-and-strongs-lexicons.mdx)). Their files are not in this repository: a script builds the installer's resource folder from copies kept outside it (`src-tauri/bundled/README.md`). Each module's About and copyright text was read on 2026-12-20, not only its `DistributionLicense` line, and both agree (TSK's on 2026-12-31). The app installs them unchanged and shows each licence line in the Library.

| Module | From | Licence and credit |
|---|---|---|
| `BSB` | Berean Standard Bible, https://berean.bible/ (SWORD module version 2.0, converted from USFM by the bsb-to-sword project) | Creative Commons CC0, a dedication to the public domain. Its authors ask that derivative works which vary from the official text do not use the Berean name; the app ships the text unchanged under its own name. Produced in cooperation with Bible Hub, Discovery Bible, unfoldingWord, Bible Aquifer, OpenBible.com and the Berean Bible Translation Committee; terms at https://berean.bible/terms.htm |
| `StrongsGreek` | Strong's Greek Bible Dictionary, from *Strong's Exhaustive Concordance* by James Strong, 1890 (SWORD module version 2.0, TEI), https://www.bf.org/ | Public domain |
| `StrongsHebrew` | Strong's Hebrew Bible Dictionary, from the same work (SWORD module version 1.2), https://www.bf.org/ | Public domain ("Copy Freely", from the module's `STRONGS.DOC`). The e-text was produced by Michael Grier in 1996. |
| `TSK` | Treasury of Scripture Knowledge, by Canne, Browne, Blayney, Scott and others, about 1880 (SWORD module version 1.4), https://crosswire.org/ | Public domain |

Any other module a user adds has its own licence, which is theirs to respect.

The tests read small fixtures in `crates/jsword-rs/tests/fixtures`. They hold a few chapters or entries of the
modules below, which may be redistributed, kept in the module format by `examples/make_fixtures.rs`, with the
module's own configuration (including its credits) and a `FixtureNote` line. The `Syn*` modules there are
invented text and have no source.

| Fixture | From | Licence and credit |
|---|---|---|
| `ASV` | American Standard Version (1901), https://www.ebible.org/bible/asv/ | Public domain |
| `FxEnglish` | Berean Standard Bible, https://berean.bible/ | Public domain (CC0). Its authors ask that derivative works which vary from the official text do not use the Berean name, so the excerpt is renamed. Produced in cooperation with Bible Hub, Discovery Bible, unfoldingWord, Bible Aquifer, OpenBible.com and the Berean Bible Translation Committee; terms at https://berean.bible/terms.htm |
| `OSHB` | Open Scriptures Hebrew Bible, https://github.com/openscriptures/morphhb, based on the Westminster Leningrad Codex | The text is public domain. The Strong's and morphology tagging is by OpenScriptures.org and licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Changes: only a few chapters are kept, rewritten in SWORD's compressed format |
| `Tisch` | Tischendorf's 8th edition Greek New Testament with morphology, edited by Ulrik Sandborg-Petersen, based on G. Clint Yale's Tischendorf text and Maurice A. Robinson's Westcott-Hort text, http://morphgnt.org | Public domain ("copy freely") |
| `TSK` | Treasury of Scripture Knowledge (Canne, Browne, Blayney, Scott and others, about 1880) | Public domain |
| `StrongsGreek`, `StrongsHebrew` | Strong's dictionaries (James Strong, 1890), https://www.bf.org/ | Public domain |

Left out on purpose: modules whose own notes restrict use, even where their configuration says otherwise
(THOT: CC BY-NC-ND 4.0 in its copyright line; LXX_th: no commercial use without permission; MorphGNT:
permission given to CrossWire only; SBLGNT: free non-commercial distribution only; WHNU, TR, Elzevir, Byz and Antoniades: CC BY-NC-SA 4.0; KJV from CrossWire: GPL).
