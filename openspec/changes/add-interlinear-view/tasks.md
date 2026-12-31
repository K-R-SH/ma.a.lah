# Tasks

Two PRs, after `add-view-modes` has merged. No code is written before the plan is approved.

## 0. Before code
- [x] 0.1 You review this plan and answer the questions in `design.md`

## 1. Alignment in step-core (PR C)
- [x] 1.0 Check the Clear-Bible BSB alignments against our module and their size; ask the owner before using them
- [x] 1.1 Java recorder and goldens for STEP's word matching on the test modules
- [x] 1.2 `interlinear` module: columns, punctuation, matching rules, verse mapping; the goldens pass
- [x] 1.3 Original word and transliteration from the lexicons, many numbers at once; grammar code
- [x] 1.4 `interlinearLines` setting, TypeScript types, the Tauri command and the fake `Api`
- [x] 1.5 Measure filled places and Psalm 119 time on full modules kept outside the repository; put the numbers in the PR

## 2. The view (PR D)
- [x] 2.1 Interlinear component: wrapping columns, verse lines, right to left
- [x] 2.2 View menu entry, line checkboxes, chips and notes for what cannot be shown
- [x] 2.2a Verse numbers open `VerseMenu`, when it is merged
- [x] 2.3 Word study from the first line, with keyboard movement; red letters, Study marks, grammar marks
- [x] 2.4 Tests including axe checks; render time within the Reader limits
- [x] 2.5 Screenshots at 1360 px and 700 px, light and dark, compared with the mockup (STEP's words were compared verse by verse in PR C)
- [ ] 2.6 Update the screens, milestones and document-model pages; add the boards
