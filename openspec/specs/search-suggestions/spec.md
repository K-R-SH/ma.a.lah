# search-suggestions Specification

## Purpose

Suggestions offered while the user types a word search.

## Requirements

### Requirement: Suggestions while typing
In Word search the app SHALL list matching words as the user types, each with transliteration, original word, gloss, number of forms and, where the chosen Bible can count it, verses; the list MUST be usable by keyboard and screen reader.

#### Scenario: Transliteration
- **WHEN** the user picks Hebrew and types "tov"
- **THEN** words transliterated tov are listed, including "be pleasing", "pleasant" and the place Tob

#### Scenario: Loose spelling
- **WHEN** the user picks Hebrew and types "hesed" or "chesed"
- **THEN** חֶסֶד is listed

#### Scenario: Keyboard
- **WHEN** the user presses the Down arrow and Enter
- **THEN** the highlighted word is searched

#### Scenario: Nothing found
- **WHEN** nothing matches
- **THEN** the list says so
