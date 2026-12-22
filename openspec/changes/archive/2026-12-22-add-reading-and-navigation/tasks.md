# Tasks

Work is split into three PRs. Each waits for the previous one to merge. No code is written before the plan is approved.

## 0. Before code
- [x] 0.1 You review this plan and answer the open questions in `design.md`
- [x] 0.2 The rendering-rules table from `default.xsl` as a docs page, and a test passage set that covers each module's markup (poetry marked and not marked, headings, notes, red letters, Hebrew, Strong's), with screenshots of STEP run locally as the visual reference (taken from modules that may be redistributed, or kept out of the repository) (Covered differently: the rendering rules are on the rendering page, the fixture tests cover each module's markup, and the STEP screenshots taken from a locally run STEP were taken for comparison. No single table of every `default.xsl` rule was written.)

## 1. step-core: reading (PR A)
- [x] 1.1 Cache of open modules in `Library`, cleared on remove, import and install
- [x] 1.2 `list_books` (names, chapter counts, testament, `hasText`) from the versification and the module
- [x] 1.3 Chapter assembly from `read_ordinal_doc` (heading verse, book introduction, empty verses, `empty` chapters)
- [x] 1.4 View tree: flatten the verse trees into events, build blocks across verses (paragraph, line group, line with indentation, heading), inline nodes, note numbering
- [x] 1.5 `previous` and `next` places across books
- [x] 1.6 `resolve_reference` with `VerseKey::parse`, and `convert_place` with `map_verse`
- [x] 1.7 Error codes `invalid_reference`, `no_such_book`, `unreadable_module`, `needs_key`; module direction and language
- [x] 1.8 `ReadingState` store (`reading.json`, atomic write, defaults, dropped removed versions)
- [x] 1.9 TypeScript types for the new view and place types
- [x] 1.10 Tests with the fixture modules: Psalms (poetry), a Gospel (red letters, paragraphs), Hebrew (OSHB, right to left), Strong's words (Tisch), notes, a book without text, a module that cannot be read, a locked module, and a generous bound on a warm chapter (the figure on the full BSB is in the PR). The Java-recorded document trees are compared in M1; here the view is built from the fixture chapters

## 2. src-tauri and Reader (PR B)
- [x] 2.1 Commands `list_books`, `get_chapter`, `resolve_reference`, `convert_place`, `get_reading_state`, `set_reading_state` (no new permission)
- [x] 2.2 `Api`, the Tauri implementation and the fake `Api` (with a few chapters of invented text)
- [x] 2.3 Document renderer: one component per node type, options as props, Hebrew direction, notes inline
- [x] 2.4 Reader screen: title, version chip, previous and next (buttons and `Alt+←`/`Alt+→`), messages for empty and unreadable chapters, loading and error states
- [x] 2.5 Navigate dialog as in the design: reference field with a live "Reads as" line and errors, the book list with the Old and New Testament switch, chapter and verse grids that follow the field, focus handling. The Recent row of the design is not built (it needs a list of recent places in the reading state)
- [x] 2.6 Place in the URL, scroll to and mark the verse (reduced motion), last place restored
- [x] 2.7 Tests: component tests with the fake `Api`; Tauri mock-runtime tests; axe check of Reader and Navigate and the version dialog in light and dark (structure, in jsdom). Colour contrast and the two widths, 1280 and 360 px, were checked by hand in Chromium with axe, in the PR; no browser test runs in CI yet
- [x] 2.7b Measure the render of Psalm 119 with Study marks on (a test that fails above 300 ms on a developer machine and above 1 s on CI, best of three, in jsdom; the figure in a real Chromium is in the PR); update the rendering page
- [x] 2.8 Docs: rendering page, screens page status, Help page text (how to go to a place)

## 3. Parallel (PR C)
- [x] 3.1 `get_parallel` and the row alignment from `map_verse` (spans, empty cells, extra rows)
- [x] 3.2 Parallel screen with a splitter of our own (the design system's `ml-split` handle, no extra library), width-based limit of panes, add, remove and change version
- [x] 3.3 Panes whose version lacks the book, direction per pane, scrolling together
- [x] 3.4 Tests: alignment between KJV, MT, NRSV and Vulgate numbering using the fixtures; component tests; axe check
- [x] 3.4b Measure the render of Psalm 119 in four panes with Study marks on (a test: 800 ms locally and 2 s in CI, four times the text of the single-version limit; the figure in a real Chromium is in the PR)
- [x] 3.5 Docs: screens page, testing page, rendering page and the Help text; the contrast check covers Parallel
