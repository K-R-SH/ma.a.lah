# Spec Delta

## Purpose
Let a reader see the original-language data behind a word.

## ADDED Requirements

### Requirement: Strong's number and lemma
The app SHALL show the Strong's number and lemma of a word that carries them, when the user selects the word.

#### Scenario: Word with data
- **WHEN** the user taps a word that has a Strong's number
- **THEN** the number and lemma are shown

#### Scenario: Word without data
- **WHEN** the user taps a word that has no Strong's number
- **THEN** nothing misleading is shown, and the panel says there is no word data

### Requirement: Lexicon entry
The app SHALL show the lexicon entry for a Strong's number, and the entry MUST match the source lexicon.

#### Scenario: Open an entry
- **WHEN** the user opens the entry for a Strong's number
- **THEN** the definition shown equals the source lexicon's entry

### Requirement: Readable morphology
The app SHALL expand a morphology code into readable text, such as part of speech, tense and case.

#### Scenario: Verb code
- **WHEN** the user selects a word with a verb morphology code
- **THEN** its tense, voice, mood and person are shown in words

#### Scenario: Code not in the tables
- **WHEN** the user selects a word whose morphology code is not in the app's tables
- **THEN** the raw code is shown with a note that it cannot be expanded, and nothing is guessed
