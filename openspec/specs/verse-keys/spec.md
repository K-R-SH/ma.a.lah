# verse-keys Specification

## Purpose
Represent one verse as a key that always carries its versification, and read and write human-written references.

## Requirements

### Requirement: Keys carry their versification
A verse key SHALL belong to exactly one versification, and comparing or combining keys of different systems MUST NOT silently succeed.

#### Scenario: Keys from different systems
- **WHEN** two keys from different systems are compared
- **THEN** the comparison fails with an error unless one key is explicitly mapped first

### Requirement: Reference parsing
The library SHALL parse English book names and abbreviations with chapter and verse into a key, and SHALL accept the forms that Java JSword accepts.

#### Scenario: Abbreviated reference
- **WHEN** the text `Jn 3:16` is parsed under a system containing John
- **THEN** the key is John chapter 3 verse 16

#### Scenario: Reference corpus
- **WHEN** a corpus of references recorded from Java JSword is parsed
- **THEN** every parsed key equals the recorded result

### Requirement: Reference validation
The library SHALL reject references to chapters or verses that do not exist in the key's versification.

#### Scenario: Chapter out of range
- **WHEN** a reference names a chapter that the book does not have
- **THEN** an error names the book and the chapter

### Requirement: Reference printing
The library SHALL print a key as text that parses back to the same key.

#### Scenario: Round trip
- **WHEN** any valid key is printed and parsed again
- **THEN** the result equals the original key

### Requirement: Canonical order
Keys of one versification SHALL sort in canonical book, chapter, verse order.

#### Scenario: Sorting
- **WHEN** keys are sorted
- **THEN** their order equals the order of the versification's books, then chapters, then verses
