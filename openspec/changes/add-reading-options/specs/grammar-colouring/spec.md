## ADDED Requirements

### Requirement: Colour words by part of speech
With grammar colours on, the app SHALL colour the first letter of each word whose morphology code names a verb, noun, adjective, participle or pronoun, in the colour of that category, in the Reader and in every Parallel pane. A word with no such code MUST NOT be coloured, and the app MUST NOT guess a category.

#### Scenario: Greek participle
- **WHEN** a word carries `robinson:V-PAP-NSM` and grammar colours are on
- **THEN** its first letter has the participle colour

#### Scenario: Hebrew word with a prefix
- **WHEN** a word carries `oshm:HC/Vqw3ms` and grammar colours are on
- **THEN** its first letter has the verb colour, and the letter keeps its vowel points

#### Scenario: KJV Old Testament verb
- **WHEN** a word carries a `strongMorph` verb number of a form that is not a participle
- **THEN** its first letter has the verb colour

#### Scenario: Preposition
- **WHEN** a word's only code is a preposition
- **THEN** the word is not coloured

#### Scenario: Colours without Study marks
- **WHEN** grammar colours are on and Study marks are off
- **THEN** words are coloured, have no line below and cannot be tapped

### Requirement: Say what the colours mean
While grammar colours are on and something on show is coloured, the app SHALL show a key that names each colour in words.

#### Scenario: Key
- **WHEN** grammar colours are on in the KJV at John 3
- **THEN** a key names Verb, Noun, Adjective, Participle and Pronoun with their colours

### Requirement: Switch grammar colours
The app SHALL switch grammar colours on and off from the top bar of the Reader and from Settings, and both SHALL show the same saved setting.

#### Scenario: Top bar
- **WHEN** the user presses Grammar in the top bar
- **THEN** the text is coloured at once and the Settings switch is on

### Requirement: No grammar data
When nothing on show has a category, the Grammar button SHALL be dimmed, and pressing it SHALL name the versions that have no grammar data without changing the setting.

#### Scenario: BSB
- **WHEN** the BSB is shown alone and the user presses Grammar
- **THEN** a message says the BSB has no grammar data here
