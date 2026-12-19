# Design

## Which modules

The licence field of a module's configuration is not enough. THOT says CC BY in `DistributionLicense` and CC BY-NC-ND in its copyright line; LXX_th says public domain and also forbids commercial use without permission. Both are left out. The rule for a trimmed copy (a derivative) is: public domain, CC0, or CC BY with credit, and no other statement in the module's notes that says otherwise.

| In | Why |
|---|---|
| ASV, TSK, StrongsGreek, StrongsHebrew, Tisch | public domain |
| BSB | CC0; its authors ask that derivatives do not use the Berean name, so the excerpt is `FxEnglish` |
| OSHB | text public domain, tagging CC BY 4.0 with credit in the notices |

| Out | Why |
|---|---|
| THOT | CC BY-NC-ND 4.0 in its copyright line |
| LXX_th | non-commercial use only |
| MorphGNT, SBLGNT | permission for CrossWire only; non-commercial only |
| WHNU, TR, Elzevir, Byz, Antoniades | CC BY-NC-SA 4.0 (non-commercial, and share-alike does not fit MIT-0) |
| KJV (CrossWire module) | GPL |

## What is trimmed

The tool keeps whole chapters (plus the book introduction) and, for dictionaries, a handful of entries (the first, and the ones the kept verses use). Entry bytes are copied unchanged, so odd verses survive: the Berean list markup in Joshua 18 and 19 that JSword has to repair, the Strong's Hebrew first entry that has no key. The module's configuration is copied with a `FixtureNote` line. The data files are written again with the same driver, block type and compression, and full-length index files, as real modules have.

## Synthetic modules

They carry invented words (Latin, Greek, Hebrew vocabulary), never Bible text, with real structure: Strong's numbers, morphology, notes, quotes, poetry, a verse that is not well-formed, empty verses. Each covers something no kept real module has. Java JSword is the judge: its readings are recorded as the golden, so a mistake in the fixture writer shows up as a difference, not as a silent pass.

## Two ways to run

`JSWORD_RS_MODULES` unset: fixtures and `golden/fixtures`. Set: the complete modules and `golden/`. The few assertions that name a particular verse of a real module (`MorphGNT` John 1:1, `BSB` Matthew 5:3) use a synthetic verse in the fixture run. `JSWORD_RS_REQUIRE_GOLDEN` is no longer needed: the fixtures always exist, and a missing fixture folder fails the test.

## Guarding the golden files

`tools/golden/check_golden_note.sh` runs on pull requests. If a file under `tests/golden` or `tests/fixtures` changed, `tests/golden/CHANGES.md` must have changed too.
