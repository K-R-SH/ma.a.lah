# Tasks

Three PRs, each after the previous one has merged. No code is written before the plan is approved.

## 0. Before code
- [ ] 0.1 You review this plan and answer the questions in `design.md`

## 1. step-core (PR A)
- [ ] 1.1 The five settings, with tests for defaults, a wrong type, an old settings file and a round trip
- [ ] 1.2 `GrammarKind` and the classifier, with a test for every row of the table in `design.md`, joined Hebrew codes and several codes
- [ ] 1.3 `grammar` on `Inline::Word`, in Reader and Parallel chapters; TypeScript types and the fake `Api`
- [ ] 1.4 Measure on the full KJV, OSHB and a tagged Greek module (kept outside the repository): share of tagged words per category; put the numbers in the PR

## 2. Display switches and font (PR B)
- [ ] 2.1 Settings rows for Headings, Verses on separate lines and Version reference; the preview follows them
- [ ] 2.2 `ChapterView` rules for the three switches, and Parallel's heading rows
- [ ] 2.3 Dyslexia-friendly font: package, root attribute, CSS, notice; check that the font has no gaps in the text shown and that Greek and Hebrew keep theirs
- [ ] 2.4 Tests: canonical title stays, poetry unchanged, verse anchors and `?v=` still work, keyboard and axe checks
- [ ] 2.5 Screenshots at 1360 px and 390 px, light and dark, compared with the boards; list what the boards do not show

## 3. Grammar colours (PR C)
- [ ] 3.1 First-letter markup, the key, the top-bar button and the Settings row
- [ ] 3.2 Dimmed button and message where nothing on show has grammar data
- [ ] 3.3 Tests: colouring with Study marks on and off, red letters, the chosen word, right-to-left, Parallel; a word is still read as one word by its accessible name
- [ ] 3.4 Psalm 119 render time with colours on stays within the current test limits
- [ ] 3.5 Contrast check in both themes; screenshots compared with `reader-grammar` and `reader-phone-grammar`
- [ ] 3.6 Update the screens, milestones and design-system pages (the colour mapping is no longer a placeholder)
