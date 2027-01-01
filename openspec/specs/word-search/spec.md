# word-search Specification

## Purpose

Searching the Bible by English meaning, Greek or Hebrew word, Strong's number or name.

## Requirements

### Requirement: Search by meaning
The app SHALL find Hebrew and Greek words whose gloss or English words match the typed English.

#### Scenario: Meaning
- **WHEN** the user picks English and types "love"
- **THEN** Hebrew and Greek words meaning love are listed separately, and choosing one lists its verses

### Requirement: Search by original word
The app SHALL find a word typed in Hebrew or Greek script, with or without points and accents, or as a Strong's number.

#### Scenario: Unaccented Greek
- **WHEN** the user picks Greek and types "αγαπη"
- **THEN** ἀγάπη is listed

### Requirement: Search by name
The app SHALL list people and places whose name matches, saying which each is.

#### Scenario: Name in both languages
- **WHEN** the user searches the name Jesus and chooses it
- **THEN** verses with any of its Hebrew and Greek numbers are listed

### Requirement: Forms
Choosing a word SHALL search all its forms, and the user MUST be able to untick any.

#### Scenario: One form only
- **WHEN** the user leaves one of four forms ticked
- **THEN** only verses with that number are listed

### Requirement: Any of the numbers
A word search SHALL list each verse that has at least one chosen number, once. A Strong's number search SHALL keep requiring all numbers.

#### Scenario: Two forms
- **WHEN** a verse has only one of the two chosen numbers
- **THEN** it is listed

### Requirement: Related words
The results SHALL offer the related words of the searched word, without STEP's stop words.

#### Scenario: Follow a related word
- **WHEN** the user chooses a related word
- **THEN** that word is searched

### Requirement: Bible without Strong's numbers
A word search in a Bible without Strong's numbers SHALL say so and name installed Bibles that have them.

#### Scenario: Plain Bible
- **WHEN** the chosen Bible has no Strong's numbers
- **THEN** no empty result list is shown
