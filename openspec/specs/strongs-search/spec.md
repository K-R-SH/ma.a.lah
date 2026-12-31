# strongs-search Specification

## Purpose

Find every verse that contains a given Strong's number, and show which Strong's numbers the words of a search carry.

## Requirements

### Requirement: Search by Strong's number
The app SHALL find all verses of a Bible that contain a given Strong's number, as an exact match on the number, written with its language letter (`G509`, `H430`), and show the number's lexicon headword when the lexicon is installed.

#### Scenario: One number
- **WHEN** the user searches Strong's number G26
- **THEN** every verse with G26 is listed and no verse with a different number is listed, and each word that carries the number is marked in its verse

#### Scenario: Several numbers
- **WHEN** the user enters `G25 G26`
- **THEN** only verses with both numbers are listed

#### Scenario: Number without a letter
- **WHEN** the user enters `509`
- **THEN** a message asks for `G` (Greek) or `H` (Hebrew), as in `G509`, and no search runs

#### Scenario: Number nobody carries
- **WHEN** the number is not in any verse of the Bible
- **THEN** the screen says so, and the lexicon headword is still shown if the lexicon has the number

### Requirement: Zero-padded numbers
The app SHALL treat Strong's numbers that differ only by leading zeros as the same number, whichever form the module uses, and MUST apply the same rule when indexing and when searching. A letter after the number (an extended Strong's number such as `H1234a`) is indexed both with and without the letter, so a search without the letter finds it and a search with the letter finds only it.

#### Scenario: Padded and unpadded forms
- **WHEN** the user searches H430, and one Bible tags the word as H0430 and another as H430
- **THEN** both Bibles return the verses with that number, and a search for H0430 returns the same verses as H430

#### Scenario: Different numbers stay different
- **WHEN** the user searches H43
- **THEN** verses that contain only H430 are not returned

#### Scenario: Extended number
- **WHEN** a verse is tagged `H1234a` and the user searches `H1234`, and then `H1234a`, and then `H1234b`
- **THEN** the verse is found by the first two and not by the third

### Requirement: Bibles without Strong's data
If the chosen Bible has no Strong's data, the app SHALL say so instead of returning an empty list, and MUST say it in the Bible chooser too.

#### Scenario: Plain Bible
- **WHEN** the user searches by Strong's number in a Bible without that data
- **THEN** a message says the Bible has no Strong's data and suggests a Bible that has

### Requirement: Matches by Strong's number
After a words or phrase search in a Bible that has Strong's data, the app SHALL offer up to three Strong's numbers that the matched words carry, most frequent first, each with its headword, transliteration and a button that searches that number. It MUST be based on the words that were matched, not on the lexicon text, and MUST NOT be shown when no matched word carries a number or the Bible has no Strong's data.

#### Scenario: Born again
- **WHEN** the user searches the phrase `born again` in the KJV
- **THEN** the panel offers the numbers the matched words carry, G509 (on "again") among them, each with its headword, and "Search every verse with G509" runs that search

#### Scenario: No data
- **WHEN** the Bible has no Strong's data
- **THEN** the panel is not shown

#### Scenario: Large result sets
- **WHEN** a search has more than 100 hits
- **THEN** the panel is based on the first 100 verses found, whichever page is shown, and says so

### Requirement: Strong's search in several Bibles
The app SHALL search Strong's numbers in every chosen Bible that has Strong's data, list each verse once, and name the chosen Bibles that were skipped for lack of data.

#### Scenario: One Bible without data
- **WHEN** the KJV and a Bible without Strong's data are chosen and the user searches G26
- **THEN** the KJV's verses are listed and a note names the other Bible

#### Scenario: No chosen Bible has data
- **WHEN** none of the chosen Bibles has Strong's data
- **THEN** the screen says so instead of showing an empty list
