# Spec Delta

## Purpose
Let readers keep their own marks and notes, stored only on their device.

## ADDED Requirements

### Requirement: Bookmarks, highlights and notes
The app SHALL let the user add, change and remove bookmarks, highlights and notes on verses.

#### Scenario: Add a note
- **WHEN** the user adds a note to a verse
- **THEN** the note is shown on that verse

### Requirement: Persistence
User marks and notes SHALL survive restarting the app.

#### Scenario: Restart
- **WHEN** the app is closed and opened again
- **THEN** all bookmarks, highlights and notes are still there

### Requirement: Versification-safe anchors
Marks SHALL be attached to verse keys with their versification, so they stay on the right verse when the user views another version.

#### Scenario: Other version
- **WHEN** a note made in one version is viewed in a version with different numbering
- **THEN** the note appears on the corresponding verse

### Requirement: Local only
User data MUST NOT leave the device unless the user exports it.

#### Scenario: Offline use
- **WHEN** the user adds notes with no network
- **THEN** they are saved and no network request is made
