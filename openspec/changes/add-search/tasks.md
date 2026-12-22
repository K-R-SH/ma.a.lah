# Tasks

Work is split into two PRs (E and F; A to D are `add-tei-parser` and `add-word-study`). Each waits for the previous one. No code is written before the plan is approved.

## 0. Before code
- [ ] 0.1 You review this plan and answer the questions in `design.md`

## 1. step-core: search (PR E)
- [ ] 1.1 `StrongsNumber` (from `add-word-study`, or here if that has not merged), normalisation tests
- [ ] 1.2 `verse_text`: flatten a verse document (included and excluded node rules, spacing, per-range Strong's numbers) with tests for notes, variants, headings, poetry lines and Hebrew
- [ ] 1.3 The fold tokenizer (UAX #29, maqaf, range-based mark folding, final sigma), with tests per script (Latin, Greek polytonic, Hebrew pointed and cantillated, Arabic and Devanagari unchanged) and a test that the index and the query use the same function
- [ ] 1.4 Index build (verse numbers 1 and up only): schema, worker, progress, atomic rename, `meta.json`, cancel, cleanup of old and half-built directories, bumped schema version
- [ ] 1.5 Build queue: after install and import, for the bundled BSB after first start, and on demand; hooks in the Library's install, import and remove paths
- [ ] 1.6 Queries: words, phrase, Strong's; scope (whole, OT, NT, passage text) with the module's versification; paging
- [ ] 1.7 Highlighting and cutting long verses; `Matches by Strong's number`; `count_strongs`
- [ ] 1.8 Recorded query list: extend `tools/golden/Search.java` and the spike's 44 queries (words, accents, Hebrew points, Strong's padded and unpadded) with phrase queries in English, Greek and Hebrew, one-word phrases, a phrase across a maqaf and across a line break, and common words. Record JSword's sets for the fixture modules; list every difference with its reason in `tests/golden/CHANGES.md`
- [ ] 1.9 Phrase check with the real `verse_text` and tokenizer: repeat the spike's 31 phrase queries (kept in `/mnt/project-files/ma-a-lah/m2b-plan/search-spike/`) against a brute-force scan before anything else is built on top; report the result
- [ ] 1.10 Tests: every query of the list equals the scan, and equals JSword's or is a listed superset; a damaged index is rebuilt; a replaced module gets a new index; highlighting marks at least one token for every hit
- [ ] 1.11 Figures on the full BSB, in release mode: build time, index size, search time of a common word; in the PR. Compare with the 10 s rebuild and 100 ms search targets
- [ ] 1.12 `cargo deny` and the coverage floors; new dependencies noted in the PR

## 2. src-tauri and the Search screen (PR F)
- [ ] 2.1 Commands `search`, `index_status`, `ensure_index`, `count_strongs`; events `index-progress` and `index-done`; `Api`, the Tauri implementation and the fake `Api` (a tiny invented Bible)
- [ ] 2.2 Search screen: field, mode switch, Bible and scope menus, "Book or range" field with "Reads as", result list with marks, count line, "Show 100 more"
- [ ] 2.3 States: empty, no results, building with progress, no Strong's data, scope not understood, no text in the testament, error
- [ ] 2.4 "Matches by Strong's number" and "Search in" panels; narrow layout (chips and compact card)
- [ ] 2.5 URL state, Reader's Search button, Navigate's way into Search, nav item enabled (the `app-shell` spec change)
- [ ] 2.6 Word panel: "Search G509" and the verse-count row (`add-word-study` task 4.1)
- [ ] 2.7 Tests: each state, keyboard path, axe, a result opens the Reader at the verse, a search survives reload, the count is announced
- [ ] 2.8 Compare the real screens with the boards `Search` and `Search-Phone` at 1360 px and 390 px (screenshots in the PR), and list what the boards do not show
- [ ] 2.9 Docs: the architecture page on search (what was built), ADR 0004's consequences (footnotes, tokenizer rule), a line in the app's help page on what is searched, the screens and milestones pages
