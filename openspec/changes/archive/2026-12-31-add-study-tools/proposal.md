# Proposal

## Why

Readers want to keep what they find: notes, highlights and bookmarks. They also expect to follow cross-references from a verse.

## What Changes

- Bookmarks, highlights and notes on verses, stored on the device, with export and import of a backup file.
- The Notes & bookmarks screen.
- A verse menu in the Reader and Parallel, opened from the verse number.
- References inside a Bible's own notes can be followed.
- A cross-reference panel fed by STEP's three passage tables (Old Testament used in the New, Old Testament parallels, Harmony of the Gospels) and by the Treasury of Scripture Knowledge (TSK), which comes with the app.
- Recent places in the Go to passage dialog.

Out of scope: syncing between devices, sharing notes, tags, highlighting single words, formatted note text, commentaries in general, verse vocabulary and related verses by Strong's numbers (the word study change), timelines and maps (M5).

Milestone: M3.

## Capabilities

### New Capabilities
- `notes-and-bookmarks`: user-created marks and notes kept locally.
- `cross-references`: related verses shown for a verse.

### Modified Capabilities
- `reference-navigation`: recent places.

## Impact

- A new local database for user data (SQLite) in `step-core`.
- ThML parsing in `jsword-rs` (`add-thml-parser`, a prerequisite for the TSK panel).
- One more module in the installer (ADR 0009 changes).
