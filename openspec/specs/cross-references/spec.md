# cross-references Specification

## Purpose

Show verses related to the verse being read.

## Requirements

### Requirement: References in a Bible's notes
A reference inside a note of the text SHALL be usable to see the verse it names and to open it.

#### Scenario: Footnote reference
- **WHEN** the user opens a note and chooses a reference in it
- **THEN** the verse text is shown with a way to open it, and Back returns to where the user was

### Requirement: Cross-references for a verse
The app SHALL show the TSK entry of a verse, with its text and every reference usable, when TSK is installed. TSK comes with the app and can be removed.

#### Scenario: Verse with references
- **WHEN** the user chooses Cross-references on a verse that has some
- **THEN** they are listed in the order of the entry, and choosing one shows the verse text with a way to open it

#### Scenario: Other numbering
- **WHEN** the open Bible numbers verses differently from TSK
- **THEN** the entry of the matching verse is shown, and each reference is written in the open Bible's numbering

#### Scenario: Verse without references
- **WHEN** the verse has no entry
- **THEN** the panel says there are none when neither TSK nor a passage table has any

#### Scenario: TSK not installed
- **WHEN** TSK has been removed
- **THEN** the panel says so and links to the Library, and still shows the passage tables

### Requirement: Passage tables
The app SHALL show, for a verse, the rows that name it in the tables of Old Testament passages used in the New Testament, Old Testament parallels and the Harmony of the Gospels, with every passage usable.

#### Scenario: Quotation from either side
- **WHEN** the verse quotes the Old Testament, or is quoted in the New
- **THEN** the other passage is listed under a heading that says which

#### Scenario: Gospel harmony
- **WHEN** the verse is part of an event in the harmony
- **THEN** the event is named with the passages of the other Gospels

### Requirement: Verse preview
A preview of a referenced verse SHALL stay open until the user closes it, be movable, resizable and minimisable, and allow several to be open at once.

#### Scenario: Compare while reading
- **WHEN** the user opens a preview and scrolls the text or opens another reference
- **THEN** the first preview stays open

#### Scenario: Minimise and restore
- **WHEN** the user minimises a preview and restores it
- **THEN** only its title bar shows while minimised, and it returns at its earlier size

### Requirement: Unreadable references
A reference that cannot be read MUST NOT stop the rest of the entry from being shown.

#### Scenario: Bad reference
- **WHEN** an entry holds a reference that cannot be parsed
- **THEN** it is shown as plain text
