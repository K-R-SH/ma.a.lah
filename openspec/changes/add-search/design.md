# Design

## Approach

**Where the code lives.** Search is a `search` area of `step-core` (no Tauri). It reads verses through the same cached module handles as the Reader, parses them with `jsword-rs`'s OSIS parser, and uses Tantivy for the index. `src-tauri` adds commands and one event; the React app adds the Search screen. Nothing goes into `jsword-rs`.

```mermaid
flowchart LR
  UI["Search screen"] -->|"search, index_status, ensure_index"| T["src-tauri commands"]
  T -->|"index-progress, index-done"| UI
  T --> S["step-core: search"]
  S --> X[("Tantivy index per Bible<br/>data/indexes/…")]
  S --> L["Library: open module handles"]
  L --> J["jsword-rs: Module, osis::parse"]
```

### The text that is indexed

One function, `verse_text(doc) -> VerseText`, flattens a verse's document tree (the same tree the Reader builds from) into a string plus the position of each word node, and everything else uses it: indexing, highlighting and "Matches by Strong's number". The rules, which are also the answer to the footnote question in the old spec:

- Included: text nodes in the verse, in order, including words, quotations, divine names and emphasis; headings that the module marks as part of the verse (`canonical`, the psalm title in Hebrew numbering).
- Excluded: notes and the cross-references inside them, alternate readings (`Variant`), section headings that are not part of the verse.
- A line or paragraph boundary is a space; adjacent word nodes keep the spaces the text has.
- `VerseText` also keeps, for each character range, the Strong's numbers of the word node it came from (empty if none).

JSword indexes footnotes in a separate field and does not search them by default; searching the verse as read matches that. It is the same for every Bible (spec).

### Tokenizer

The spike's rule, with two corrections found while designing. Pipeline for text and queries alike: split by UAX #29 (`unicode-segmentation`, `unicode_words`) after treating the maqaf U+05BE as a separator → lowercase → Unicode NFD → remove marks in U+0300–U+036F (Latin and Greek accents, breathings, the iota subscript and so on) and in the Hebrew points and cantillation ranges U+0591–U+05BD, U+05BF, U+05C1–U+05C2, U+05C4–U+05C5 and U+05C7 (leaving the punctuation characters of that block) → NFC → fold final sigma `ς` to `σ`. Two corrections to the spike, which stripped every combining mark: marks of other scripts stay (Arabic and Devanagari vowel signs are part of their letters), and the folding is a rule of ranges, tested with a string of each script. The same function is used for the index and for the query, so they cannot drift. Folding before or inside the tokenizer is the rule in the spec; it matters because Tantivy's own tokenizers split Hebrew words at the points (spike finding).

Not done on purpose: stemming, stop words, synonyms, spelling variants (`color`/`colour`), Hebrew final-letter folding. The recorded Java results decide whether any of these is needed for parity; the first three are off in the product.

### Index

- **Location and name.** `<data>/indexes/<module-id>/<digest>-v<N>/`. `digest` is the digest of the module's files (the function `step-core` uses for bundled modules), read once and kept until the library changes. `N` is a constant of the code, bumped when the schema or tokenizer changes. An index whose directory name does not match is ignored and deleted; a module's other indexes are deleted when a new one is ready or when the module is removed (the Library's existing remove path calls it, as it clears the module cache today).
- **Schema.** `ord` (the verse ordinal in the module's versification: u64, fast field, stored), `text` (tokenised with the fold tokenizer, positions recorded, not stored), `strongs` (multi-valued, raw terms, normalised: `G509`, and `H1234` plus `H1234a` for an extended number). Verse text is not stored: results read the verse from the module, so the index stays small (spike: 2.5 to 4.2 MB per Bible).
- **A small `built.json`** next to the index (Tantivy keeps its own `meta.json` there): verse count, number of verses and words with Strong's numbers, and the digest; the schema version is part of the directory name. It answers "has Strong's data" without opening the index, and it is written last, so a directory without it is an unfinished build.
- **Building.** A worker thread walks `entry_ordinals()`, skips ordinals whose verse number is 0 (the module, testament, book and chapter headings: JSword does not index them either, and the spike found them as false hits, for example the ASV title page matching "to be"), parses each verse, writes documents, commits once at the end into `<digest>-v<N>.tmp`, writes `built.json`, and renames the directory. Progress (verses done of total) goes to an event at most every 250 ms. A removed module, a quit, or a second request for the same module cancels or joins the build. A `.tmp` directory left by a crash is deleted at the next start. No resume: a build is a few seconds (spike: about 1 to 2 s per Bible on a desktop, three times slower on a low-end phone), so starting again is cheaper than the bookkeeping. If the real figure on the full BSB is above 10 s in release mode, resume is reconsidered.
- **When.** After a Bible is installed or imported (and for the bundled BSB right after first-start installation), one build at a time, queued, on one background thread; and on demand when a search needs a missing index (it jumps the queue). This is the owner's question 4 below.
- **Dependencies.** `tantivy` 0.25 (the version the spikes tested; 0.27 asks for Rust 1.88, and the workspace declares 1.80) with only `mmap` and `lz4-compression`, so the C-based `zstd` is not built; `unicode-segmentation` and `unicode-normalization` for the tokenizer. `cargo deny` licence and advisory checks run in the PR.

### Queries

`search(query) -> SearchResults`, where a query is `{ module, mode: "words" | "phrase" | "strongs", text, scope }`.

- **Words**: tokenise the text; every token must be in the verse (a term query per token, all required). One token is one term query.
- **Phrase**: the tokens as a phrase query (positions). One token is a term query. Punctuation between words does not break a phrase (`born, again`), because tokens are the words only.
- **Strong's**: parse each whitespace-separated item with `StrongsNumber` (`G`/`H` letter required) and require all of them on the `strongs` field.
- **Scope**: whole Bible (no filter), Old Testament, New Testament (ordinal ranges from the versification), or text parsed as a passage (`jsword-rs`'s passage parser, `add-passages`) into ordinal ranges. Hits are all matching ordinals, collected and then intersected with the scope; a Bible has at most about 31,000 verses, so there is no need for a clever filter.
- **No scoring.** Results are the sorted ordinals. A page is `offset..offset+limit` of that list (100 per page); the query is cheap, so each page request re-runs it instead of keeping a cursor on the Rust side.

```
SearchResults {
  state: "ready" | "building"         // a search queues a missing index
  progress?: { done, total }        // when building
  total: number                      // all hits in the scope
  hits: Hit[]                        // the requested page
  hasStrongsData: boolean
  strongsMatches: StrongsMatch[]     // see below; words and phrase modes only, page 1 only
  scopeNote?: string                 // "The Bible has no Old Testament text" and the like
}
Hit = { place: Place, text: Piece[] }        // Piece = { text, marked }
StrongsMatch = { number: "G509", count: number, headword?, transliteration? }
```

**Highlighting.** For each hit on the page the verse is read and flattened with `verse_text`, tokenised with the same tokenizer and offsets, and the tokens that the query matched are marked (words: each token equal to a query token; phrase: the run of tokens that equals the phrase; Strong's: the word nodes that carry a requested number). Using the index's own tokenizer on the text is what makes marking right for accents and Hebrew points; Tantivy's snippet generator is not used because it folds nothing. Long verses are cut around the first mark.

**Matches by Strong's number.** For the verses on page 1, the Strong's numbers on word nodes that overlap a marked token are counted by the number of verses; the top three are returned with the headword from the lexicon (the same lookup as word study, cached). The count is of the 100 verses shown, and the panel says so when there are more hits. It needs the word study lexicon (`add-word-study` PR B); without it the panel shows numbers only.

**Verse count for the word panel.** `count_strongs(module, number) -> { count, scope: "nt" | "ot" | "both" }` is a term query without reading verses; the label follows where the hits are.

### Commands and events

| Command | Returns | Notes |
|---|---|---|
| `search(query, offset, limit)` | `SearchResults` | Never blocks on a build: it answers `building` with progress. |
| `index_status(module)` | `{ state, progress?, hasStrongsData? }` | For the Bible chooser. |
| `ensure_index(module)` | nothing | Queue a build if none exists. |
| `count_strongs(module, number)` | `{ state, count, scope }` | For the word panel. |
| `read_search_range(module, text)` | the range as it reads | For the "Reads as" line: Navigate's parser gives one place, not a range. |

Events: `index-progress { module, done, total }` and `index-done { module, error? }`. The screen re-runs its search when `index-done` arrives for its Bible. Errors: `invalid_scope` (the text is not a reference; carries what the Bible has), `bad_strongs_number`, `index_failed`.

### The screen

`Search` follows the boards `Search` and `Search-Phone`:

- Field with a clear button; mode as a three-part switch (Words, Phrase, Strong's number); "In:" menu of installed Bibles; scope menu with Whole Bible, Old Testament, New Testament and "Book or range…" (a small field using the same reference parser as Navigate, with its "Reads as" line).
- Result count line ("3 verses contain the phrase 'born again' in the King James Version"), result rows (reference, Bible tag, text with the `phrase-highlight` mark), "Show 100 more".
- Right column (desktop): "Matches by Strong's number" and "Search in" (the Bibles, a check on the chosen one). Below 992 px the column goes below the field and above the results as chips and a compact card.
- A search runs on Enter; the controls re-run it at once. Navigate offers "Search for it instead" when what is typed is not a reference.
- The search is in the address (`#/search?q=…&mode=…&in=…&scope=…`), so back and reload work and the Reader's Search button and the word panel's button are plain links.
- States the boards do not show, drawn with design-system parts: empty field, no results, building (progress bar and "Building the search index for the BSB…"), Bible without Strong's data, scope not understood, error. This is the list for the owner's review of the real screens.
- Differences from the boards, on purpose: no **Sort** menu (M3; Bible order only), and the scope menu has the four entries above instead of "Whole Bible" only. The board's "Search in" text says only Bibles with an index appear; the plan lists every installed Bible and marks the ones still building, so a Bible is never missing from the list.

## What the second spike found (2026-12-22)

Run while settling the questions below. The spike program is not in the repository; the phrase queries it used are listed at the end of this section, so that task 1.9 can repeat them.

**JSword's search, run on the ASV fixture** (Lucene query parser, `content` field):
- No operator means OR: `love world` returned 12 verses, which is the 5 with `love` plus the 7 with `world`. `love AND world` and `+love +world` returned 0, because no verse has both. A lowercase `and` is an ordinary word (`love and world` returned 206); STEP's code turns it into AND before sending.
- English is not stemmed: `loves` finds nothing, `love` and `loved` are different. The common word `the` is not dropped (209 verses).
- Wildcards (`love*`, `lov?`), fuzzy (`born~`), `-word` and quoted phrases all work.
- Unaccented Greek finds nothing (`"εν αρχη"` returned 0; the accented phrase found the verse). Hebrew without points finds the verses.

**Tantivy phrases** (UAX #29 words, the range-based fold of this design, positions): 31 phrase queries on English, polytonic Greek and pointed Hebrew, including one-word phrases, phrases across a comma, and Hebrew phrases across a maqaf. Every result equals an independent scan of the same text.

**Against JSword's phrases:** the same verses, except:
1. Tantivy returned the book or testament heading ordinals (verse 0) as hits, JSword does not index them. Fixed by indexing verse 1 and up (see Index).
2. Greek without accents: only Tantivy finds the verses (known).
3. Hebrew `אלהים את` in Genesis 1:27: Tantivy finds it, JSword does not, because a paseq `׀` sits between the words. The paseq is punctuation, so the phrase should match, as it does across a comma.

These go in the recorded differences list.

**Phrase queries used** (ASV, Tisch, OSHB fixtures): `God so loved`, `loved the world`, `the world`, `to be`, `in the beginning`, `born of water`, `light`, `world, that`, `of God`, `Jesus said`, `and the`, `ye must be born`; `εν αρχη`, `ἐν ἀρχῇ ἦν`, `ο λογος`, `ὁ λόγος`, `και ο λογος`, `θεος`, `τον κοσμον`; `בראשית ברא` (bare and pointed), `ברא אלהים`, `את השמים`, `אלהים את`, `ויאמר אלהים`, `השמים ואת הארץ`, and four phrases taken from verses that contain a maqaf.

## Decisions

- **Index the verse as read, not the raw markup.** One flattening rule for index, results and Strong's matches.
- **No scores, Bible order.** Spec and mockup agree; ranking is a later change.
- **Words are AND, phrases are phrases, no operators.** Matches the three tabs of the design. JSword's query language is not carried over (the spike compared set results, not syntax).
- **Verse text not stored in the index.** Smaller index; one source of truth for the text.
- **Stateless paging.** Cheaper than cursors and nothing to clean up.
- **Whole index rebuild, no resume.** See Index.
- **Tokenizer folds by range, not by "all marks".** Corrects the spike for non-Latin scripts.

## Questions for review

Settled with the owner on 2026-12-22 (the owner pushed back only on questions 3 and 5 of the first list; the others stand as proposed):

1. **Index timing.** After install or import, in the background, plus on demand (a few seconds of one core and a few MB per Bible).
2. **Words mode is AND, Phrase is an exact sequence.** No stemming, wildcards or AND/OR/NOT in M2b. STEP differs (JSword's Lucene parser: OR by default, operators, wildcards, fuzzy, stemming for 19 languages other than English; checked by running JSword on the ASV fixture). Owner chose the simple behaviour. The syntax (quotes, `-word`, `*`, OR) and per-language stemming, switchable per Bible, are M3 (milestones page). Copying JSword's quirks as they are is not planned.
3. **Footnotes are not searched**, for every Bible. Same as STEP's default field.
4. **Scope in M2b.** Whole Bible, Old Testament, New Testament and a typed book or range. The screens table put "scope and sort options" in M3 and the stub put "a book or range" in M2b; the plan reads them as typed range in M2b, and the book-group picker (STEP's Pentateuch, History, Gospels and Acts and so on) and sort options in M3. The owner asked for more detail and raised no objection.
5. **Mockup differences** listed above (no Sort; the "Search in" list; states with no board).

## Risks

- **Phrase queries** were not covered by the first spike. A second spike on 2026-12-22 (see the next section) ran 31 phrase queries on the ASV, Tisch and OSHB fixtures: all equal an independent scan. Remaining risk: the spike stripped tags from raw text, and the product flattens the document tree (`verse_text`), so task 1.9 repeats the check with the real function.
- **Parity with JSword's phrase results.** JSword's analyzer may drop common words, which would make some phrases differ. Mitigation: recorded and explained per query; the product behaviour (no stop words) is the one in the spec.
- **Index build time and size on a slow device.** Measured on the full BSB; the spike's figures were on small modules.
- **Tantivy on mobile (iOS) and web** are unconfirmed (ADR 0004). Desktop-only in M2b; the search API is behind `step-core`, so a change of engine would not touch the app.
- **Highlighting drift.** Marking uses the index tokenizer on re-read text; a test checks, for every hit of the recorded queries, that at least one token is marked.
- **A very common word** (`the`) matches most verses. The count, the first 100 and "Show 100 more" keep the screen light; the query itself is milliseconds.
- **Unusual versification** (a verse the scope parser places differently from the module). Scope uses the module's own versification, tested on the KJV-numbered and MT-numbered fixtures.
