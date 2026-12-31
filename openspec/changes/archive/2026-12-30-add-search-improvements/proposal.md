# Proposal

## Why

Search in M2b finds words, a phrase or Strong's numbers in one Bible, in Bible order. STEP does more: query operators, stemming, subject searches, ranked results and searching several versions. The milestones page puts these in M3, and issue #106 asks for searching several Bibles.

## What Changes

- **Search syntax** in Words mode: `"quoted phrase"`, `-word`, `word*` and `OR`.
- **Other forms of a word** (stemming), a switch kept for each Bible, for the languages the stemmer knows.
- **Several Bibles at once** (issue #106): any number of installed Bibles, starting with the ones open in Parallel; each verse is listed once, with the text of every Bible that matched.
- **Sort**: Bible order (as now) or Relevance, one Bible at a time.
- **Book groups** in the scope menu (Pentateuch, History and so on).
- **Subject search**: a fourth kind of search, over Nave's Topical Bible and the headings of the chosen Bible.

Out of scope: suggestions while typing and the word study searches (M3, a later change; see design, "Search suggestions"), STEP's advanced searches (M5), searching lexicons or notes, saved searches, fuzzy search (`born~`), grouping with brackets, lemmatising (`went` does not find `go`), sorting by original word or gloss, timeline and geography searches.

Milestone: M3.

## Capabilities

### New Capabilities
- `subject-search`: topics and headings that match typed words, and their verses.

### Modified Capabilities
- `text-search`: syntax, other word forms, several Bibles, sort, book groups.
- `strongs-search`: several Bibles.

## Impact

- `step-core`: the `search` area (query parser, stem field, merging, ranking), a new `subjects` area with a data file, one new setting.
- `src-tauri`: `search` takes a list of Bibles and a sort; a new `search_subjects` command.
- `app`: the Search screen, the fake back end, the help page.
- Every search index is rebuilt once (new index version).
- Data: Nave's Topical Bible from STEP's repository (the 1896 work is public domain; STEP's file is under its BSD-3 notice). About 3 MB, 0.7 MB compressed.
- Dependencies: Tantivy's `stemmer` feature (adds `frostem`), checked by `cargo deny`.
- Docs: milestones, screens, search architecture, third-party notices.
