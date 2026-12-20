# Tasks

Only the morphology data tasks are written so far. The rest is written when the work is near.

## 1. Morphology data
- [ ] 1.1 Measure coverage first: list the morphology codes used in a Bible that has them (for example MorphGNT, kept outside the repository), and count how many are in STEP's table (`robinson_morphology.csv`) and how many in the CrossWire Robinson module. The two tables share 1,230 codes. STEP's has 415 the module lacks, and the module has 361 STEP's lacks.
- [ ] 1.2 Decide from 1.1: STEP's table alone, or STEP's table with the Robinson module as a fallback that the user imports. Record the result in this change's design.
- [ ] 1.3 Script that turns `robinson_morphology.csv` and the Hebrew table of `tos_morph.js` into one compact file built into the app (the source files are not committed whole; the script reads them from a STEP checkout)
- [ ] 1.4 Add STEP's BSD-3-Clause notice for the copied data to `THIRD-PARTY-NOTICES.md`
- [ ] 1.5 Lookup in `step-core`: exact code, the result in words, and "code not in the tables" with the raw code kept
- [ ] 1.6 If the Robinson module is used as a fallback: read its TEI entries into fields, and mark its licence (CC BY-SA, the conf file names versions 3.0 and 4.0) in the Library
