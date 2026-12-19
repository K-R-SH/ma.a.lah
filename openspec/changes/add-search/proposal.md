# Proposal

## Why

Finding where a word or phrase occurs is a basic need. Search is also the largest replacement in the port, since Lucene indexes cannot be reused, so it is specified separately.

## What Changes

- Search words and phrases in one Bible.
- Restrict a search to a book or range.
- Search by Strong's number.
- Build indexes in the background and show progress.

Out of scope: searching several Bibles at once, subject and topic searches, search suggestions as the user types, ranking quality beyond result sets.

Milestone: M2b for `text-search`. The `strongs-search` capability and the Strong's number option are built in M3, as the [screens table](/docs/design/screens) says.

## Capabilities

### New Capabilities
- `text-search`: words and phrases in a Bible, within a range, with index building.
- `strongs-search`: verses that contain a Strong's number.

### Modified Capabilities

## Impact

- Depends on ADR 0004 and the Tantivy spike in `add-sword-parity-spikes`.
- Indexes live in the app data folder and are rebuilt locally.
