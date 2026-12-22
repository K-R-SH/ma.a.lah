# Changes to golden files and fixtures

Add a line here whenever a file in `golden/` or `fixtures/` changes. CI fails a pull request that
changes either without touching this file (`tools/golden/check_golden_note.sh`).

A golden file is what Java JSword read from the same input, so a change should be one of: new input
(a new module, chapter or reference), a different JSword build, or a fix to how the golden is
written. Say which, and which JSword commit.

- 2026-12-19: added `fixtures/` (trimmed redistributable modules and synthetic ones) and
  `golden/fixtures/` (what JSword reads from them), JSword branch `jsword-stepbible-2026Q1`,
  commit 602f519. The older files in this folder are from the complete modules and are unchanged.
- 2026-12-19: added the `Tisch` fixture (a public-domain Greek New Testament) to `fixtures/` and `golden/fixtures/`, same JSword build.
- 2026-12-20: `fixtures/README.md` wording only (the app now ships the BSB and the Strong's lexicons, so it no longer says it ships no modules). No fixture or golden file changed.
- 2026-12-22: added `golden/fixtures/entrydoc.json` (what JSword's own filter makes of every StrongsGreek and StrongsHebrew fixture entry: text hashes, and the structure for the plain-text filter), recorded with the new dictionary pass of `tools/golden/OsisDump.java`. No fixture changed; same JSword build (commit 602f519).
