## ADDED Requirements

### Requirement: Letter by verse
For every word with a Strong's number in a Bible with Strong's data, outside the Deuterocanon, the app SHALL take the number's letter from STEP's augmented Strong's table for that verse and occurrence, as STEP does.

#### Scenario: Exception
- **WHEN** the user taps G2424 in Hebrews 4:8 of the KJV
- **THEN** the sense for Joshua is open and the others are listed

#### Scenario: Default
- **WHEN** a verse is not listed for a number that has letters
- **THEN** the number's default letter is used

#### Scenario: Different numbering
- **WHEN** a Bible numbers a verse differently from the table
- **THEN** the letter is that of the same verse, by the versification mapping

#### Scenario: No sense for the letter
- **WHEN** the lexicon has no sense with the letter
- **THEN** its first sense is open

### Requirement: Letter shown
Wherever the app shows a word's Strong's number, it SHALL show the number with the word's letter, when it has one.

#### Scenario: Joshua's number
- **WHEN** the panel is open on Joshua in Hebrews 4:8
- **THEN** the number reads G2424I

### Requirement: Counts and searches by letter
The app SHALL count and search a word's lettered number when it has one, and SHALL still find every letter when searching the number without one.

#### Scenario: Joshua's verses
- **WHEN** the panel is open on Joshua in Hebrews 4:8
- **THEN** the verse count and the Verses tab list the verses of G2424I only

#### Scenario: Plain number
- **WHEN** the user searches G2424
- **THEN** verses with any letter are found
