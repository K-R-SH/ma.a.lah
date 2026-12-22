# Spec Delta

## MODIFIED Requirements

### Requirement: Reading options
The app SHALL apply the reading settings to the chapter: text size, red letters, verse numbers and Study marks.

#### Scenario: Red letters off
- **WHEN** red letters are off
- **THEN** words of Jesus are shown in the normal text colour

#### Scenario: Study marks
- **WHEN** Study marks are on
- **THEN** each word that has Strong's data has a line below it, and with Study marks off the text is clean

#### Scenario: Word tap before word study
- **WHEN** the user taps a word
- **THEN** word study opens for that word if Study marks are on and the word has study data (see the `word-study` capability), and nothing else changes in the chapter
