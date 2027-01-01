# Tasks

Four PRs, each after the previous one has merged. No code is written before the plan is approved.

## 0. Before code
- [x] 0.1 You review this plan and answer the questions in `design.md`

## 1. step-core (PR A)
- [x] 1.1 The new settings, including the chosen marks and saved sets, with tests for defaults, a wrong type, an old settings file and a round trip
- [x] 1.2 The grammar type (verb and noun parts) and reader of codes, with a test for every row of the tables in `design.md`, joined Hebrew codes, KJV verb numbers and several codes
- [x] 1.3 `grammar` on `Inline::Word`, in Reader and Parallel chapters; TypeScript types and the fake `Api`
- [x] 1.4 Measure on the full KJV, OSHB and a tagged Greek module (kept outside the repository): verbs per shape and colour, and codes that give nothing; put the numbers in the PR

## 2. Display switches and font (PR B)
- [x] 2.1 Settings rows for Headings and Verses on separate lines; the preview follows them
- [x] 2.2 `ChapterView` rules for the three switches, and Parallel's heading rows
- [x] 2.3 Dyslexia-friendly font: package, root attribute, CSS, notice; check that the font has no gaps in the text shown and that Greek and Hebrew keep theirs
- [x] 2.4 Tests: canonical title stays, poetry unchanged, verse anchors and `?v=` still work, keyboard and axe checks
- [x] 2.5 Screenshots at 1360 px and 390 px, light and dark, compared with the boards; list what the boards do not show

## 3. Grammar (PR C)
- [x] 3.1 New colour tokens and the repeating shapes; remove the part-of-speech tokens and first-letter CSS
- [x] 3.2 The line in the text, the key for Greek, Hebrew and both, the top-bar button and the Settings row
- [x] 3.3 Study marks and Grammar together, the dimmed button and its message
- [x] 3.4 Tests: each shape and colour, a phrase over a line break, red letters, the chosen and related words, right-to-left arrows, Parallel, Study marks off
- [x] 3.5 Psalm 119 render time with Grammar on stays within the current test limits
- [ ] 3.6 Contrast check in both themes; screenshots compared with the mockup, and with STEP run locally for the same verses
- [x] 3.7 Update the screens, milestones and design-system pages and the two grammar boards

## 4. Change the marks (PR D)
- [x] 4.1 The style model, STEP's six ready-made sets and saved sets
- [x] 4.2 The "Grammar marks" screen with its preview: Greek, Hebrew, voice, swap and nouns
- [x] 4.3 Ark UI Color Picker with swatches, custom colour and the contrast warning; add it to `components/ds`
- [x] 4.4 Entry from the key and from Settings; the text and key follow the style
- [x] 4.5 Tests: each set, save and reload, reset, a broken saved value, keyboard and axe checks
- [x] 4.6 Screenshots compared with the mockup; update the design-system page
