# Proposal

## Why

Finding where a word or phrase occurs is a basic need. Search is also the largest replacement in the port, since Lucene indexes cannot be reused, so it is specified separately. The spike (`add-sword-parity-spikes`, ADR 0004) showed that Tantivy can do it, with one rule for Hebrew; this change turns that into a feature.

## What Changes

- A Search screen (the nav item that the shell shows as unavailable): a field, three modes (Words, Phrase, Strong's number), the Bible to search, and a scope.
- Search words (all of them in a verse) and phrases (the exact sequence) in one Bible.
- Restrict a search to the whole Bible, the Old or New Testament, or a book or passage range typed as a reference.
- Search by Strong's number, as an exact match, with padded and unpadded forms the same.
- A result list in Bible order with the hits marked, opening the Reader at the verse.
- "Matches by Strong's number": for a words or phrase search in a Bible that has Strong's data, the Strong's number carried by the matched words, with a button that searches it.
- Search indexes are built in the background, with progress, after a Bible is installed or imported and on demand.
- The Reader's Search button and the word panel's "Search G509" and verse count (`add-word-study`) are connected.

Out of scope: searching several Bibles at once, subject and topic searches, search suggestions as the user types, ranking quality (results are in Bible order, with no score), query operators (AND, OR, NOT, wildcards, fuzzy), stemming, searching lexicons, searching notes, saving searches. Search syntax in the Words box (quotes, `-word`, `*`, OR), per-language stemming, the book-group scope picker and sort options are M3.

Milestone: M2b.

## Capabilities

### New Capabilities
- `text-search`: words and phrases in a Bible, within a range, with index building.
- `strongs-search`: verses that contain a Strong's number, and the Strong's numbers of matched words.

### Modified Capabilities
- `app-shell`: Search is no longer shown as unavailable.

## Impact

- Depends on ADR 0004 and the Tantivy spike in `add-sword-parity-spikes` (accepted), and on `add-tei-parser` only for the lexicon headword in the "Matches" panel.
- `step-core`: a `search` area (tokenizer, index build, queries, results) and the `StrongsNumber` type of `add-word-study` (if that has not merged, PR E brings it). `src-tauri`: commands and an event. `app`: the Search screen. New dependencies: `tantivy` and `unicode-segmentation`, checked against `deny.toml`.
- Indexes live in the app data folder and are rebuilt locally; a removed or replaced module loses its index.
- Docs: the architecture page on search, ADR 0004's consequences (the footnote choice), the screens and milestones pages.
