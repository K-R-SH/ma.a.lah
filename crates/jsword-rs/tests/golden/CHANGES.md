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
- 2026-12-22: added `golden/fixtures/search.tsv` (the verses JSword's own Lucene search finds in the ASV, OSHB and Tisch fixtures for words, phrases and Strong's numbers), recorded with `tools/golden/Search.java`, same JSword build (commit 602f519). No fixture changed. `step-core`'s search (`crates/step-core/tests/search.rs`) finds every verse JSword finds, and more only for these reasons:
  - **A number spelled another way.** JSword finds a number only as the module writes it: `H430` and `H776` find nothing in the OSHB (it writes `H0430`), `H07225` nothing in the ASV (it writes `H7225`). We read all spellings as one number.
  - **Greek without accents.** `εν αρχη`, `θεος` and the like find nothing in JSword. We fold accents and breathings.
  - **A paseq between two words** (Genesis 1:27, `אלהים את`): JSword misses the phrase. The paseq is punctuation, like a comma.
  - **A maqaf typed in the query** (`עַל־פְּנֵ֣י`): JSword joins the two words and finds nothing, although it finds them typed with a space. We split at the maqaf in the text and in the query.
  - Not a difference in the recorded sets, by design: we do not index verse 0 (module, testament, book and chapter headings), and JSword does not either.
- 2026-12-27: added `golden/fixtures/thml.json` (the references and a text hash of every entry of the TSK fixture, recorded with the new `tools/golden/ThmlDump.java`), same JSword build (commit 602f519). On the complete TSK, all 31,148 entries JSword reads as XML give the same references and text; the other 6 are skipped, since JSword removes their tags.
