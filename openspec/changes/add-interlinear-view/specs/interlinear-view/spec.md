# Spec Delta

## Purpose
Show the original-language text and its translation aligned word by word.

## ADDED Requirements

### Requirement: Word-by-word alignment
The app SHALL show each original-language word of a passage together with its translated word, aligned so that the pairs can be read in order.

#### Scenario: Passage with word data
- **WHEN** the user opens the interlinear view of a passage in modules that carry word data
- **THEN** each original word is shown with its translation, in text order, and the output matches the reference screenshots recorded from STEP for the test passages

### Requirement: Word details
Selecting a word in the interlinear view SHALL show the same Strong's, lexicon and morphology information as the normal reading view.

#### Scenario: Select a word
- **WHEN** the user selects a word in the interlinear view
- **THEN** its Strong's number, lemma and morphology are shown

### Requirement: Missing word data
When a module has no word data, the app SHALL say that the interlinear view is unavailable for it.

#### Scenario: Plain Bible
- **WHEN** the user opens the interlinear view with a Bible that has no word data
- **THEN** a message says the view is unavailable for that module
