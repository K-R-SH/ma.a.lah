# Tasks

One PR per group, each after the one it needs has merged. No code is written before the plan is approved.

## 0. Before code
- [ ] 0.1 You review this plan and `add-thml-parser`, and answer the questions in `design.md`
- [ ] 0.2 Boards for what the design lacks (see `design.md`), approved before PRs C to E

## 1. ThML (PR A)
- [ ] 1.1 The tasks of `add-thml-parser`

## 2. User data core (PR B)
- [ ] 2.1 `rusqlite`: minimum Rust version, `cargo deny`, schema, migrations, a damaged file
- [ ] 2.2 Items, references, search text; tests for one bookmark and highlight per verse, range notes, restart
- [ ] 2.3 Anchors: tests with KJV and MT fixtures, a psalm title, a missing book
- [ ] 2.4 Export and import: merge by id, bad file, no partial import
- [ ] 2.5 Recent places; commands, TypeScript types, fake back end

## 3. Marks in the text (PR C, needs B)
- [ ] 3.1 Verse button and the shared `VerseMenu` (only our items added if word study created it first), keyboard and touch
- [ ] 3.2 Highlights and signs in Reader and Parallel; "Add note" in the menu and the word panel
- [ ] 3.3 Tests: red letters, selected word, right-to-left, poetry, verse numbers hidden, accessibility
- [ ] 3.4 Screenshots at 1360 px and 390 px, light and dark, compared with the boards

## 4. Notes screen and recent places (PR D, needs B and C)
- [ ] 4.1 List, filters, search, detail, new note, delete with Undo, unsaved changes
- [ ] 4.2 Export and import; Recent chips in Navigate; enable the Notes item
- [ ] 4.3 Screen and accessibility tests; screenshots compared with the boards; help page

## 5. Cross-references (PR E, needs A and C)
- [ ] 5.1 `cross_references` and `passage_text`, with numbering tests
- [x] 5.1a Passage tables: conversion script, every reference form read, lookup from either side, BSD-3 notice
- [ ] 5.2 The panel, the floating preview (drag, resize, minimise, keyboard, phone width), references in notes, Back
- [ ] 5.3 TSK in the bundled resources, ADR 0009, third-party notice; measure the installer and the longest entry
- [ ] 5.4 Screen and accessibility tests; screenshots compared with the boards; milestones and screens pages
