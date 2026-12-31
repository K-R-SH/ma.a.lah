# interlinear-view Specification

## Purpose

Show a text word by word with what stands behind each word.

## Requirements

### Requirement: Columns from the first version
The interlinear view SHALL show the words of the first version in its own order, one column each, verse by verse, and no text of it MAY be dropped.

#### Scenario: Untagged words
- **WHEN** a verse has words without Strong's numbers
- **THEN** they are shown in place with nothing under them

#### Scenario: Hebrew first
- **WHEN** the first version is a Hebrew Bible
- **THEN** the columns run right to left and an English line under them reads left to right

### Requirement: Matching words of other versions
Under each word the view SHALL show the words of each other version that carry the same Strong's number in the corresponding verse, matched as STEP does (`InterlinearProviderImpl`), and proven by goldens recorded from Java.

#### Scenario: Same number twice
- **WHEN** a number occurs twice in a verse
- **THEN** the first occurrence gets the other version's first word with that number and the second gets the second

#### Scenario: No counterpart
- **WHEN** another version has no word with the number
- **THEN** the place under the word is empty, apart from STEP's bracketed fill-ins

#### Scenario: Numbers that disagree
- **WHEN** most words that two same-language versions share carry different numbers
- **THEN** the other version's chip says its numbers may be wrong

#### Scenario: Renumbered psalm
- **WHEN** the versions number a psalm differently
- **THEN** words are matched between the corresponding verses

### Requirement: Lines under a word
The user SHALL be able to show the dictionary form, its transliteration and the grammar code under each word, and the choice MUST still be there after a restart. The app MUST NOT guess a line it has no source for.

#### Scenario: One version
- **WHEN** only the BSB is shown in interlinear with the Strong's lexicons installed
- **THEN** each tagged word has its dictionary form and transliteration under it

#### Scenario: Lexicon missing
- **WHEN** the lexicon for a testament is not installed
- **THEN** those lines are left out and the View menu says why

### Requirement: Word details
Selecting a word of the first version SHALL open the same word study as the normal view.

#### Scenario: Select a word
- **WHEN** the user selects a word in the interlinear view
- **THEN** its Strong's number, meaning and morphology are shown

### Requirement: Missing word data
The app SHALL say when the interlinear view, or one version in it, cannot be shown for lack of word data.

#### Scenario: Plain first version
- **WHEN** the first version has no Strong's numbers and the user opens the View menu
- **THEN** Interlinear is dimmed and says why

#### Scenario: Plain second version
- **WHEN** another version has no Strong's numbers
- **THEN** it has no line and its chip says it has no word data
