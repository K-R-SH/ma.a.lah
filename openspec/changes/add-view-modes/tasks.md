# Tasks

Two PRs, the second after the first has merged. No code is written before the plan is approved.

## 0. Before code
- [x] 0.1 You review this plan and answer the questions in `design.md`

## 1. step-core (PR A)
- [x] 1.1 `reference` on `Cell::Text`; tests with a renumbered psalm and a merged verse
- [x] 1.2 Word differences: `Differs` mark and `Removed` inline, with tests for added, missing, reordered, case, accents, Hebrew points, punctuation, merged and split verses, red letters and tagged words split by a mark, another language, and no spaces
- [x] 1.2a Grade the marks by Strong's number, with tests for reworded, new, untagged and wrongly tagged text; measure the threshold on the full modules
- [x] 1.3 `view` and `differences` in the reading state (defaults, old file, unknown value, round trip); `versionReference` setting
- [x] 1.4 TypeScript types, the Tauri command and the fake `Api`
- [x] 1.5 Measure Psalm 119 in six versions with differences on; put the time in the PR

## 2. Views (PR B)
- [x] 2.1 View menu, address parameters and the remembered choice
- [x] 2.2 Interleaved view, version chips and Add version outside the column grid
- [ ] 2.2a Verse numbers of interleaved groups open `VerseMenu`, when it is merged
- [x] 2.3 Show differences in columns and interleaved, with its dimmed state and the other-language note
- [x] 2.4 Version reference in Settings and on the interleaved lines
- [x] 2.5 Tests: word study, `?v=`, right-to-left beside left-to-right, a missing book, keyboard and axe checks
- [x] 2.6 Screenshots at 1360 px and 700 px, light and dark, compared with the mockup; check the underline against Study marks
- [x] 2.7 Update the screens, milestones and inventory pages
- [ ] 2.7a Add the boards
