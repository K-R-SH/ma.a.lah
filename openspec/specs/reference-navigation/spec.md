# reference-navigation Specification

## Purpose

Let the user move to a place in a Bible by picking it or typing a reference.

## Requirements

### Requirement: Navigate by choice
The app SHALL let the user move to any book, chapter and verse of the open Bible, and the pickers SHALL offer only places that exist in that Bible's numbering.

#### Scenario: Pick a book and chapter
- **WHEN** the user picks Romans and chapter 8
- **THEN** Romans 8 is shown

#### Scenario: Only real places
- **WHEN** the user picks Obadiah
- **THEN** the chapter picker offers chapter 1 only, and the verse picker offers the verses of that chapter

#### Scenario: Books of the version
- **WHEN** the open version has the Apocrypha, or lacks some books
- **THEN** the book picker lists the books of that version, in its order

### Requirement: Navigate by typed reference
The app SHALL accept a typed reference and open the place it names, using the names and abbreviations of the book list.

#### Scenario: Abbreviated reference
- **WHEN** the user types `Jn 3:16`
- **THEN** John 3 opens with verse 16 in view

#### Scenario: Chapter only
- **WHEN** the user types `Romans 8`
- **THEN** Romans 8 opens at its first verse

#### Scenario: Book only
- **WHEN** the user types `Psalms`
- **THEN** Psalm 1 opens

#### Scenario: Reference that does not exist
- **WHEN** the user types a reference to a chapter the book does not have
- **THEN** a message says the reference is not valid and what the book has, and the current place stays open

#### Scenario: Text that is not a reference
- **WHEN** the user types words that are not a reference
- **THEN** a message says the text is not a reference, and the current place stays open

### Requirement: Show the target verse
The app SHALL bring the verse that was navigated to into view and mark it, and the mark MUST NOT depend on motion.

#### Scenario: Verse in view
- **WHEN** John 3:16 is opened
- **THEN** verse 16 is scrolled into view and marked, and with reduced motion the mark appears without animation

### Requirement: Changing the version keeps the place
The app SHALL keep the place when the user changes the version, using the verse mapping when the numbering differs, and MUST NOT change the version when the new one has no such book.

#### Scenario: Different numbering
- **WHEN** the user changes from a version with KJV numbering to one with Hebrew numbering while reading Psalm 3
- **THEN** the corresponding place of the new version is shown

#### Scenario: Book missing
- **WHEN** the user changes to a version that has no text of the book being read
- **THEN** the version stays as it was and a message names the book

### Requirement: Keyboard and address
Navigation SHALL work by keyboard, and the current place SHALL be part of the page address so that it survives a reload.

#### Scenario: Keyboard
- **WHEN** the user opens the Navigate dialog with the keyboard, types a reference and presses Enter
- **THEN** the place opens and the focus returns to the chapter

#### Scenario: Reload
- **WHEN** the page is reloaded at Romans 8
- **THEN** Romans 8 is shown again

### Requirement: Recent places
The Go to passage dialog SHALL offer the places most recently visited, newest first, without repeats, and remember them after a restart.

#### Scenario: Return to a recent place
- **WHEN** the user chooses a recent place
- **THEN** it opens in the current version, in that version's numbering
