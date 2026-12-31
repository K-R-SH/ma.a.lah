# Design

## What STEP does, and what we take

Read in `STEPBible/step` at `64fb815f`; the JSword query behaviour was run for `add-search`.

| STEP / JSword | Here |
|---|---|
| Words are OR by default; `AND`, `+`, `-`, quotes, `*`, `?`, `~` | Words stay AND (M2b decision). Quotes, `-`, `*`, `OR` |
| Stems 19 languages other than English, in a hidden field | A visible per-Bible switch, English included, off by default |
| Ranked order only for one version | Relevance only for one Bible |
| Several versions are searched together and shown interleaved | One row per verse with each matching Bible's text |
| Subject search: ESV/NIV headings, Nave, Nave extended | Nave (root and subheading) and the chosen Bible's headings |
| Sort by original spelling or gloss for multi-number word searches | Not taken: our number search needs all the numbers, so there is nothing to group by |

STEP's headings search always adds the ESV and NIV. Neither may be shipped, so ours uses the headings of the Bibles the person chose.

## Search syntax

A small parser in `step-core` (`search/syntax.rs`), used only in Words mode. Phrase mode takes everything as words, as now.

```
query  = clause+                 all clauses must hold
clause = "-"? alt
alt    = item ("OR" item)*       OR binds tighter than the space
item   = word | word-with-* | "quoted words"
```

`faith OR hope love` means (faith or hope) and love. `OR` and `AND` count only in capitals; `AND` changes nothing. `-` counts only at the start of an item, so `well-being` stays two words. `*` stands for any run of letters, needs at least two letters beside it, and is not allowed inside quotes. A query of only `-` items, an `OR` without a word on each side, and a `*` rule broken each give a message naming the problem, and the previous results stay. Folding applies to every item, so wildcards work on unaccented Greek and unpointed Hebrew.

Tantivy: `BooleanQuery` (Must, MustNot, Should), `PhraseQuery` for quotes, `RegexQuery` for `*`. Marking uses the same parsed tree; excluded items are never marked.

## Other word forms

A second indexed field, `stem`, holds each word run through the stemmer for the Bible's language (Arabic, Danish, Dutch, English, Finnish, French, German, modern Greek, Hungarian, Italian, Norwegian, Portuguese, Romanian, Russian, Spanish, Swedish, Tamil, Turkish). Ancient Greek (`grc`) and Hebrew are not stemmed. When the switch is on for a Bible, plain words in Words mode query `stem` and the word as typed (a stemmer can treat an accented word differently once the accents are left off); quotes, `*`, Phrase mode and Strong's stay exact. The field is always built where the language is supported, so the switch acts at once. The setting is a list of module ids in `Settings`, and a removed module leaves the list. The control is hidden when no chosen Bible can be stemmed.

As built: the screen puts the Bible's choice in the query (`forms`), and `ModuleSummary.stemmable` says whether the switch is shown, so it appears before any index exists. Words that stand together (a hyphenated word beside `OR` or `-`) stay exact. On the full BSB the stems take the index from 2.55 MB and 1.9 s to 3.53 MB and 2.6 s.

## Several Bibles

`SearchQuery.module` becomes `modules` (one or more installed Bibles, with no upper limit). When Search is opened without Bibles in its address, the versions open in Parallel are chosen (from the reading state), or the one being read. The person ticks or unticks any installed Bible in "Search in" and in the menu on narrow windows; the last one cannot be unticked. A row shows the texts of all the Bibles that matched, and the results keep the existing Pagination component, 25 rows a page. Each Bible is searched on its own index, so a verse matches when one Bible's text satisfies the whole query. Words are never combined across Bibles.

Hits are merged by verse. Each hit ordinal is mapped to KJVA with `jsword_rs::mapping::map_verse` (a psalm title that maps to verse 0 counts as verse 1); hits with the same KJVA verse make one row, rows are in KJVA order, and each text keeps its own Bible's reference. With one Bible nothing is mapped and the order is the module's own, as now. The scope is applied per Bible in its own numbering.

A Bible without an index is queued and the others' results are shown, with a note that names the ones still building; the search re-runs on `index-done`. A Bible that lacks the testament, or has no Strong's data for a number search, is named in a note and skipped. The address holds `in=KJV,WEB`, and an old address with one id still works.

"Matches by Strong's number" counts the first 100 rows, over the Bibles that have Strong's data.

## Sort

Bible order stays the default. Relevance uses Tantivy's BM25 score (ties in Bible order), and applies to Words and Phrase with one Bible. Scores from different indexes cannot be compared, so the menu is disabled for several Bibles, with the reason. It is not offered for Strong's or Subject. The board `Search` already has this menu.

## Book groups

The scope menu gains Pentateuch, History, Wisdom and poetry, Prophets, Gospels and Acts, Paul's letters, and Other letters and Revelation. Each is a fixed list
of books (`Gen;Exod;Lev;Num;Deut` and so on) passed as `Scope::Range`, so `step-core` does not change.
A range such as `Job-Song` would follow the Bible's own book order, which differs in Hebrew and
Russian Bibles. A group the chosen Bibles have no text in is disabled.

## Subject search

- **Data.** `tools/subjects/build.py` turns STEP's `nave.txt` (about 22,000 entries under about 4,700 topics, with "see also") into `crates/step-core/data/nave.tsv.gz`, loaded on first use.
- **Matching.** English stems of the typed words must all be in the topic name or the subheading (STEP's extended Nave search). A match on the topic name lists all its subheadings. No Tantivy index: a scan of 22,000 short lines is fast enough, and a test sets a time limit.
- **Verses.** Nave's references are in KJV numbering. They are mapped to the chosen Bible; a subheading whose verses the Bible lacks is left out. Verse text is read only for the subheading that is opened.
- **Headings.** The index gains a `heading` field with the section headings of each Bible (not searched by the other modes, so their rule is unchanged). Matching headings are listed with their verse.
- **Screen.** A fourth tab, "Subject": topics with their subheadings and reference counts, opening to verses; then "Headings in <Bible>". The scope applies to both.
- Nave is in English. With a Bible in another language the topics stay English and the screen says so.

As built (core): the data is 22,271 subheadings of 4,672 topics (0.6 MB). `search_subjects(modules, text, scope)` gives `{ topics, headings, building, skipped, scopeNote }`; topics need no index, so they are told while the headings are still being built. `get_subject_verses(modules, id, scope, offset, limit)` gives the rows of a search with nothing marked, and `id` holds for one version of the app. A subheading's count is its verses in KJV numbering that any chosen Bible has in the scope; one that only says what to see also is kept. The lists of parallel passages that some Bibles put under a heading are not headings. On the full BSB (release build) the index takes 3.6 MB and 2.2 s; the first subject search takes about 0.13 s, and `of`, the commonest word (3,200 topics), about 0.06 s after it.

As built (screen): the board `Subject` (accepted 2026-12-27) with verse counts in place of "passages". Added without a board: pages of 25 topics and of 25 verses, "See also" links (they search for the topic named), "Show all headings" after ten, and the empty, error and indexing states. The open subheading, both page numbers and the lists shown in full are in the address.

## Search suggestions

The M3 item "search suggestions" has no owner. It does **not** fit here. STEP's suggestion box is how it reaches meaning, Greek and Hebrew word searches: it needs a gloss and transliteration index over the lexicons, the subject list, and references, which is a capability of its own. It should be its own change, after this one (subject topics) and after the lexicon choice (STEP's lexicons). The owner put it in M3 together with the word study searches (by English meaning, by Greek or Hebrew word with its forms and related words, and by name), and put STEP's advanced searches in M5 (2026-12-26); the milestones page lists both.

## Commands and types

```
SearchQuery   { modules: Vec<String>, mode: words|phrase|strongs, text, scope, sort: bible|relevance, forms: bool }
SearchResults { state, building: Vec<{module, progress}>, total, hits: Vec<Hit>,
                skipped: Vec<{module, reason}>, strongsMatches, stemmable: Vec<String> }
Hit           { key: Place, texts: Vec<{module, place, text: Vec<Marked>}> }
search_subjects(modules, text, scope)          -> { topics, headings }
get_subject_verses(modules, topicId, offset)   -> hits
```

As built: `BuildingBible` and `SkippedBible` name the entries of `building` and `skipped`. With several Bibles the other-forms switch is on when any chosen Bible has it on, and turns it on or off for all that can be stemmed. On six copies of the full BSB (release build), a page of `the` (23,600 rows) takes about 0.12 s and a page of `love` with its Strong's matches about 0.19 s, so the mapping is not cached.

`count_strongs` is unchanged, so the word panel is not affected. A new error code, `bad_query`, carries the syntax messages.

## Shared files

Two other M3 plans run at the same time (module downloads; display switches and grammar colouring).

| File | Change here | Likely overlap |
|---|---|---|
| `crates/step-core/src/settings.rs`, `app/src/ipc/generated/Settings.ts` | stemming list | display switches and grammar colouring |
| `src-tauri/src/lib.rs` | `search` types, two commands | both |
| `app/src/ipc/{api,tauri,types,fake}.ts`, `generated/` | new and changed types | both |
| `app/src/ipc/fakeSearch.ts` | syntax, several Bibles | none expected |
| `crates/step-core/src/library.rs`, `search/service.rs` | forget the setting on removal | module downloads (uninstall, update) |
| `app/src/screens/Search.tsx`, `lib/search.ts`, `components/search/*` | most of the screen | none expected |
| `THIRD-PARTY-NOTICES.md`, `docs/.../milestones.mdx`, `screens.mdx`, help page | entries | both |

The fake back end keeps a simple version of each rule, enough for screen tests.

## Mockup

The board `Search` covers Sort and the "Search in" list. There is **no board** for choosing several Bibles, a verse with several texts, the other-forms switch, book groups, syntax messages or the Subject tab. They are to be drawn and approved in the UI design before their screen work starts.

## Risks

- Index size and build time grow with `stem` and `heading`; measure on the full BSB against M2b (1.8 s, 2.5 MB).
- A very broad wildcard or a search for `the` in many Bibles means about 31,000 hits to map for each one; measure with every installed Bible, and cache the mapping if a page takes over 200 ms.
- Phrase results must not change for queries without operators: the recorded M2b query list is re-run.
- Nave's references may not all parse; the build script lists those it drops.

## Questions for review

Each has the answer the plan assumes.

1. Subject search uses Nave and the chosen Bibles' headings.
2. Several Bibles give one row per verse, with no limit on their number.
3. Other word forms is off by default.
4. Book groups are included here.
5. Suggestions are a separate change.
