# Tasks

Each group is one pull request. Screen work waits for its approved board.

## 1. Sort and book groups
- [x] 1.1 `sort` on `SearchQuery`; ranked results with BM25, ties in Bible order; tests
- [x] 1.2 Sort menu and book groups in the scope menu; address, fake back end, screen tests

## 2. Search syntax
- [ ] 2.1 Parser with its error messages; unit tests for every rule in the spec
- [ ] 2.2 Queries and marking from the parsed tree; recorded M2b queries give the same results
- [ ] 2.3 Screen messages, help page text, fake back end

## 3. Other word forms
- [ ] 3.1 Stemmer feature, `stem` field, index version bump; `cargo deny`
- [ ] 3.2 Per-Bible setting, switch on the screen, removal clears it
- [ ] 3.3 Measure index size and build time on the full BSB

## 4. Several Bibles
- [ ] 4.1 `modules` in the query, merge by KJVA verse, skipped and building notes; tests with KJV-numbered and MT-numbered fixtures
- [ ] 4.2 Board for the chooser and a multi-text row, approved
- [ ] 4.3 Screen, address, fake back end, measure a common word over many Bibles

## 5. Subject search, core
- [ ] 5.1 `tools/subjects/build.py`, data file, third-party notice
- [ ] 5.2 Topic matching and reference mapping; `heading` field; tests
- [ ] 5.3 `search_subjects` and `get_subject_verses`

## 6. Subject search, screen
- [ ] 6.1 Board for the Subject tab, approved
- [ ] 6.2 Tab, states, fake back end, screen and accessibility tests
- [ ] 6.3 Docs: milestones, screens, search architecture
