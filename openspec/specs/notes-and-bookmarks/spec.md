# notes-and-bookmarks Specification

## Purpose

Let readers keep their own marks and notes, stored only on their device.

## Requirements

### Requirement: Bookmarks, highlights and notes
The app SHALL let the user add, change and remove bookmarks, highlights and notes on verses. A verse has at most one bookmark and one highlight and any number of notes. A note MAY cover a range of verses within one chapter and MAY list other references the user adds.

#### Scenario: Add a note
- **WHEN** the user adds a note to a verse and saves it
- **THEN** the verse shows that it has a note, and the note is listed on the Notes screen

#### Scenario: Highlight
- **WHEN** the user highlights a verse with one of the colours
- **THEN** the whole verse takes that colour in every version that shows it, and red letters and word marks stay readable

#### Scenario: Delete and undo
- **WHEN** the user deletes a note, bookmark or highlight
- **THEN** it disappears, and an Undo offered in a message restores it unchanged

### Requirement: Verse menu
The Reader and Parallel SHALL offer, from a verse number, the actions for that verse, usable with a mouse, touch and the keyboard.

#### Scenario: Keyboard
- **WHEN** the user moves to a verse number with the keyboard and presses Enter
- **THEN** the menu opens, and Escape closes it and returns the focus to the number

### Requirement: Notes screen
The app SHALL list notes, bookmarks and highlights, newest first, filtered by kind, searchable by the user's own text and by reference, and open each one in the Reader.

#### Scenario: Search
- **WHEN** the user types part of a note, in any letter case and without accents
- **THEN** the matching items are listed

#### Scenario: Unsaved note
- **WHEN** the user leaves a note with unsaved changes
- **THEN** the app asks before discarding them

### Requirement: Persistence
User marks and notes SHALL survive restarting and updating the app, and removing the Bible they were made in.

#### Scenario: Restart
- **WHEN** the app is closed and opened again
- **THEN** all bookmarks, highlights and notes are still there

#### Scenario: Damaged database
- **WHEN** the database cannot be read at start
- **THEN** the app keeps the damaged file aside, says so, and does not overwrite it

### Requirement: Versification-safe anchors
Marks SHALL be attached to verse keys with their versification, so they stay on the right verse when the user views another version.

#### Scenario: Other version
- **WHEN** a note made on Psalm 51:1 in the KJV is viewed in a Bible with Hebrew numbering
- **THEN** the note appears on Psalm 51:3

#### Scenario: Verse the version lacks
- **WHEN** the viewed version has no matching verse
- **THEN** nothing is marked, and the item stays on the Notes screen

### Requirement: Backup
The app SHALL export all marks and notes to a file the user chooses and import such a file again.

#### Scenario: Import twice
- **WHEN** the same file is imported into a library that already has its items
- **THEN** nothing is duplicated, and the newer of two versions of an item wins

#### Scenario: Bad file
- **WHEN** the file is not a valid backup
- **THEN** nothing changes and a message says why

### Requirement: Local only
User data MUST NOT leave the device unless the user exports it, and MUST NOT be written to logs.

#### Scenario: Offline use
- **WHEN** the user adds notes with no network
- **THEN** they are saved and no network request is made
