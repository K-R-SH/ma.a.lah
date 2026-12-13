# Proposal

## Why

A verse number means nothing without its numbering scheme. Reading verses, mapping between translations and parsing typed references all need versification systems and verse keys that behave like Java JSword.

## What Changes

- Versification systems as data, with book, chapter and verse counts.
- Verse mapping between systems.
- Verse keys that are always tied to one versification, with parsing, printing and validation of references.

Out of scope: passages and ranges beyond a single verse key (see `add-passages`), reference parsing in languages other than English (later), reading module text, any UI.

Milestone: M1.

## Capabilities

### New Capabilities
- `versification`: numbering systems for books, chapters and verses, and mapping between them.
- `verse-keys`: single-verse keys bound to a versification, with reference parsing, printing and validation.

### Modified Capabilities

## Impact

- Part of the `jsword-rs` crate.
- Versification tables are generated or embedded data, checked against Java JSword.
