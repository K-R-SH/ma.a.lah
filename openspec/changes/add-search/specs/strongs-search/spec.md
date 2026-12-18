# Spec Delta

## Purpose
Find every verse that contains a given Strong's number.

## ADDED Requirements

### Requirement: Search by Strong's number
The app SHALL find all verses of a Bible that contain a given Strong's number, as an exact match on the number.

#### Scenario: One number
- **WHEN** the user searches Strong's number G26
- **THEN** every verse with G26 is listed and no verse with a different number is listed

### Requirement: Zero-padded numbers
The app SHALL treat Strong's numbers that differ only by leading zeros as the same number, whichever form the module uses, and MUST apply the same rule when indexing and when searching.

#### Scenario: Padded and unpadded forms
- **WHEN** the user searches H430, and one Bible tags the word as H0430 and another as H430
- **THEN** both Bibles return the verses with that number, and a search for H0430 returns the same verses as H430

#### Scenario: Different numbers stay different
- **WHEN** the user searches H43
- **THEN** verses that contain only H430 are not returned

### Requirement: Bibles without Strong's data
If the chosen Bible has no Strong's data, the app SHALL say so instead of returning an empty list.

#### Scenario: Plain Bible
- **WHEN** the user searches by Strong's number in a Bible without that data
- **THEN** a message says the Bible has no Strong's data
