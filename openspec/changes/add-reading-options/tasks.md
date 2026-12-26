# Tasks

Three PRs, each after the previous one has merged. No code is written before the plan is approved.

## 0. Before code
- [ ] 0.1 You review this plan and answer the questions in `design.md`

## 1. step-core (PR A)
- [ ] 1.1 The five settings, with tests for defaults, a wrong type, an old settings file and a round trip
- [ ] 1.2 The verb grammar type and classifier, with a test for every row of the tables in `design.md`, joined Hebrew codes, KJV verb numbers and several codes
- [ ] 1.3 `grammar` on `Inline::Word`, in Reader and Parallel chapters; TypeScript types and the fake `Api`
- [ ] 1.4 Measure on the full KJV, OSHB and a tagged Greek module (kept outside the repository): verbs per shape and colour, and codes that give nothing; put the numbers in the PR

## 2. Display switches and font (PR B)
- [ ] 2.1 Settings rows for Headings, Verses on separate lines and Version reference; the preview follows them
- [ ] 2.2 `ChapterView` rules for the three switches, and Parallel's heading rows
- [ ] 2.3 Dyslexia-friendly font: package, root attribute, CSS, notice; check that the font has no gaps in the text shown and that Greek and Hebrew keep theirs
- [ ] 2.4 Tests: canonical title stays, poetry unchanged, verse anchors and `?v=` still work, keyboard and axe checks
- [ ] 2.5 Screenshots at 1360 px and 390 px, light and dark, compared with the boards; list what the boards do not show

## 3. Grammar (PR C)
- [ ] 3.1 New colour tokens and the repeating shapes; remove the part-of-speech tokens and first-letter CSS
- [ ] 3.2 The line in the text, the key for Greek, Hebrew and both, the top-bar button and the Settings row
- [ ] 3.3 Study marks and Grammar together, the dimmed button and its message
- [ ] 3.4 Tests: each shape and colour, a phrase over a line break, red letters, the chosen and related words, right-to-left arrows, Parallel, Study marks off
- [ ] 3.5 Psalm 119 render time with Grammar on stays within the current test limits
- [ ] 3.6 Contrast check in both themes; screenshots compared with the mockup, and with STEP run locally for the same verses
- [ ] 3.7 Update the screens, milestones and design-system pages and the two grammar boards
