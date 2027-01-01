# matched-morphology Specification

## Purpose

Grammar codes for words in Bibles that tag Strong's numbers only, matched from STEPBible's tagged original texts.

## Requirements

### Requirement: One code or nothing
For a word without its own morphology code in a listed Bible, the app SHALL show a code only when every occurrence of the word's Strong's number in that verse of the tagged Hebrew or Greek text has the same code.

#### Scenario: One code
- **WHEN** a BSB word's number occurs once, or always with one code, in that verse
- **THEN** that code is expanded, labelled as from the Hebrew or Greek text

#### Scenario: Codes differ
- **WHEN** the number occurs in the verse with two different codes
- **THEN** no morphology is shown for the word

#### Scenario: Bible not listed
- **WHEN** the word is in a Bible that is not on the list, such as the ASV
- **THEN** no matched morphology is shown

#### Scenario: Own code
- **WHEN** the module gives the word a code
- **THEN** that code is shown and nothing is matched

### Requirement: Matched sense
Where the verse gives one extended number for a word's number, the lexicon SHALL open that sense.

#### Scenario: Joshua
- **WHEN** the user taps G2424 in Acts 7:45
- **THEN** the sense for Joshua is open and the others are listed
