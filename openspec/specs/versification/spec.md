# versification Specification

## Purpose
Define the numbering systems that modules use for books, chapters and verses, and map verses between them the way Java JSword does.

## Requirements

### Requirement: Supported systems
The library SHALL provide every versification system shipped with Java JSword, and each system MUST report the same books, chapter counts and verse counts as Java JSword.

#### Scenario: Counts match the reference
- **WHEN** the book, chapter and verse counts of each system are compared with the recorded Java output
- **THEN** every count is equal

#### Scenario: Masoretic numbering
- **WHEN** a Hebrew module that uses Masoretic (MT) numbering is read, for example a Hebrew Old Testament and a Hebrew-aligned English Bible
- **THEN** every verse of the module maps to the same verse as Java JSword; a Hebrew module read with the default Protestant numbering is a failure, because about 80% of its verses would be wrong

#### Scenario: Other numbering systems
- **WHEN** a Greek New Testament that uses NRSV numbering (Revelation, Jude and 3 John differ) and a Bible that uses KJV numbering are read
- **THEN** each module's verses equal the recorded Java output with no verse shifted

### Requirement: Module versification
The library SHALL select a module's versification from its configuration, and SHALL use the default system when the configuration names none.

#### Scenario: Named system
- **WHEN** a module's configuration names a supported system
- **THEN** that system is used for the module

#### Scenario: Unknown system
- **WHEN** a module's configuration names a system the library does not provide
- **THEN** an error names the module and the system

### Requirement: Verse mapping
The library SHALL map a verse from one system to another so that results equal the recorded Java mapping table, and MUST return an empty result, not a wrong verse, when no mapping exists.

#### Scenario: Mapped verse
- **WHEN** a verse is mapped between two systems that number it differently
- **THEN** the result equals the recorded Java mapping for that verse

#### Scenario: Verse with no counterpart
- **WHEN** a verse has no counterpart in the target system
- **THEN** the result is empty
