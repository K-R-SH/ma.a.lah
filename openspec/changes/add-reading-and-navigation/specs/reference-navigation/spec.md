# Spec Delta

## Purpose
Let the user move to a place in a Bible by picking it or typing a reference.

## ADDED Requirements

### Requirement: Navigate by choice
The app SHALL let the user move to any book, chapter and verse of the open Bible.

#### Scenario: Pick a book and chapter
- **WHEN** the user picks Romans and chapter 8
- **THEN** Romans 8 is shown

### Requirement: Navigate by typed reference
The app SHALL accept a typed reference and open the place it names.

#### Scenario: Abbreviated reference
- **WHEN** the user types `Jn 3:16`
- **THEN** John 3 opens with verse 16 in view

#### Scenario: Reference that does not exist
- **WHEN** the user types a reference to a chapter the book does not have
- **THEN** a message says the reference is not valid and the current place stays open
