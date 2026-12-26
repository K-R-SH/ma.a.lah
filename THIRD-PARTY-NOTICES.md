# Licences in this repository

| Part | Licence | File |
|---|---|---|
| Everything not named below (app, `step-core`, docs, tools) | MIT-0 | [LICENSE](LICENSE) |
| `crates/jsword-rs`, including its `data/` folder | LGPL-2.1-or-later | [crates/jsword-rs/LICENSE](crates/jsword-rs/LICENSE), [NOTICE](crates/jsword-rs/NOTICE) |
| Anything copied from STEP | BSD-3-Clause | below |
| `crates/step-core/data/morphology-greek.json` and `morphology-hebrew.json` (STEP Bible's morphology tables, reformatted) | CC BY 4.0 | [below](#stepbible-data) |
| `crates/step-core/data/morphology-oshm.json` (Open Scriptures Hebrew Morphology, reformatted) | CC BY 4.0 | [below](#open-scriptures-hebrew-morphology) |

## jsword-rs

`jsword-rs` is a Rust port of [JSword](https://github.com/STEPBible/jsword) (LGPL-2.1-or-later) and keeps that licence. An application that uses it as a library can have any licence, but a shipped build carries the LGPL's conditions for this crate: give the recipient the crate's source and let them replace it with a modified version.

## STEP

[STEP](https://github.com/STEPBible/step) is BSD-3-Clause. This repository does not copy STEP's code. If any file does (for example text from STEP's user guide), it must be listed here with STEP's copyright notice and licence text, which BSD-3-Clause requires:

> STEP's copyright line and licence text go here, copied from the LICENSE file in the STEP repository.

Copied so far: nothing. The design tokens (colours, fonts) follow STEP's look; they are values, not copied files.

## STEPBible-Data

The tables that explain morphology codes in the word panel are made from TEGMC, "Translators Expansion of Greek Morphology Codes" (`crates/step-core/data/morphology-greek.json`), and TEHMC, "Translators Expansion of Hebrew Morphology Codes" (`morphology-hebrew.json`), both published in [STEPBible-Data](https://github.com/STEPBible/STEPBible-Data). The data is by [STEP Bible](https://www.stepbible.org) (Tyndale House, Cambridge) and is licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Source: <https://github.com/STEPBible/STEPBible-Data>.

**Changes.** `tools/morphology/build.py` turns the source text file into JSON. It keeps the code, the labelled fields, the one-line summary and the sentence of each full morphology code, and leaves out the example sentences, the text after the last record and the double quotes that enclose some sentences, and it collapses white space. Fields that TEHMC writes inside another field (`Stem=Qal (hence Action=Simple; Voice=Active)`) are written as fields of their own. The words STEP writes in capitals to stress them are shown in bold and in lower case by the app. Nothing else is edited. STEP asks that its files are not reposted, so the raw file is not in this repository: the script reads a checkout of STEPBible-Data.

## Open Scriptures Hebrew Morphology

For the Hebrew and Aramaic codes that STEP Bible's table lacks, the word panel uses the descriptions in `parsing/Oshm.xml` of the [Open Scriptures Hebrew Bible Project](https://github.com/openscriptures/morphhb), licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). CrossWire's `OSHM` module is made from the same file.

**Changes.** `tools/morphology/build.py` splits each entry into one description for each part of its code, leaves out the language name and collapses white space. The result is `crates/step-core/data/morphology-oshm.json`.

## Open Scriptures Hebrew Lexicon

The Hebrew and Aramaic words that head a Hebrew entry in the word panel are from `HebrewStrong.xml` of the [Open Scriptures Hebrew Lexicon](https://github.com/openscriptures/HebrewLexicon), licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

**Changes.** `tools/morphology/build.py` keeps only each Strong's number and its headword. The result is `crates/step-core/data/headwords-hebrew.json`.

## Verb form numbers

The stems and forms behind the KJV's verb numbers (`TH8804`) are from the [Open Scriptures Hebrew Bible](https://github.com/openscriptures/morphhb), licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

**Changes.** `tools/morphology/verb_numbers.py` matches the numbers tagged in CrossWire's `KJV` module to the verbs of the Hebrew text, and keeps only each number with its stem and form (`crates/step-core/data/morphology-verbs.json`). No text of either source is in the result.

## SWORD modules

Three complete modules come with the app ([ADR 0009](docs/content/docs/adr/0009-ship-bsb-and-strongs-lexicons.mdx)). Their files are not in this repository: a script builds the installer's resource folder from copies kept outside it (`src-tauri/bundled/README.md`). Each module's About and copyright text was read on 2026-12-20, not only its `DistributionLicense` line, and both agree. The app installs them unchanged and shows each licence line in the Library.

| Module | From | Licence and credit |
|---|---|---|
| `BSB` | Berean Standard Bible, https://berean.bible/ (SWORD module version 2.0, converted from USFM by the bsb-to-sword project) | Creative Commons CC0, a dedication to the public domain. Its authors ask that derivative works which vary from the official text do not use the Berean name; the app ships the text unchanged under its own name. Produced in cooperation with Bible Hub, Discovery Bible, unfoldingWord, Bible Aquifer, OpenBible.com and the Berean Bible Translation Committee; terms at https://berean.bible/terms.htm |
| `StrongsGreek` | Strong's Greek Bible Dictionary, from *Strong's Exhaustive Concordance* by James Strong, 1890 (SWORD module version 2.0, TEI), https://www.bf.org/ | Public domain |
| `StrongsHebrew` | Strong's Hebrew Bible Dictionary, from the same work (SWORD module version 1.2), https://www.bf.org/ | Public domain ("Copy Freely", from the module's `STRONGS.DOC`). The e-text was produced by Michael Grier in 1996. |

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
