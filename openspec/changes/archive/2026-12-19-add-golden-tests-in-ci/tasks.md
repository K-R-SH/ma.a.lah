# Tasks

## 1. Fixtures

- [x] 1.1 Decide which modules can be committed (public domain, CC0, CC BY with credit, and nothing else in their notes that restricts use) and which cannot
- [x] 1.2 Write `examples/make_fixtures.rs`: trim real modules (zText, zCom, zLD, RawLD) and write synthetic ones (NRSV, MT, LZSS, zText4, RawText, zLD with links), the same output every time
- [x] 1.3 Generate `tests/fixtures`, and record what Java JSword reads from them in `tests/golden/fixtures`
- [x] 1.4 Credits and licences in `THIRD-PARTY-NOTICES.md`, and a README in the fixtures folder

## 2. Tests and CI

- [x] 2.1 The module tests read the fixtures when `JSWORD_RS_MODULES` is not set, and the complete modules when it is
- [x] 2.2 CI runs them (no environment variable needed)
- [x] 2.3 Add a check that fails when a golden file or fixture changes without a note in `tests/golden/CHANGES.md`
- [x] 2.4 Confirm that a corrupted fixture makes a test fail
