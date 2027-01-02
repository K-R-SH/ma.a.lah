# grammar-marks Specification

## Purpose

How the Bible text shows the grammar of verbs and nouns with a line below each word and with colour, the key that explains the marks, and how the reader changes them.

## Requirements

### Requirement: Verb grammar on the Strong's line
With Grammar and Study marks on, the line below each verb SHALL show its grammar by shape and colour, following STEP's defaults (`color_code_grammar.js`): for Greek the shape is the tense and the colour the mood; for Hebrew and Aramaic the shape is the form and the colour the kind of stem. This applies in the Reader and in every Parallel pane. A word MUST NOT have a second line, and the app MUST NOT guess grammar for a word without a known verb code.

#### Scenario: Greek present participle
- **WHEN** a word carries `robinson:V-PAP-NPM`
- **THEN** its line is dashed and has the participle colour

#### Scenario: Greek command
- **WHEN** a word carries `robinson:V-AAM-2P`
- **THEN** its line is solid and has the command colour

#### Scenario: Hebrew verb with a prefix
- **WHEN** a word carries `oshm:HC/Vhw3ms`
- **THEN** its line has the shape of the past forms and the causative colour

#### Scenario: KJV Old Testament verb
- **WHEN** a word carries a `strongMorph` verb number the app knows
- **THEN** its line shows the form and stem of that number

#### Scenario: Noun
- **WHEN** a tagged word is not a verb
- **THEN** it keeps a plain, quieter line

### Requirement: Say what the lines mean
While Grammar shows something, the app SHALL show a key that names each shape and colour in words, for the languages on show.

#### Scenario: Greek key
- **WHEN** Grammar is on in the KJV at Matthew 28
- **THEN** the key names the Greek tenses by shape and the moods by colour

#### Scenario: Matched codes
- **WHEN** Grammar is on in the BSB
- **THEN** the key says its codes are matched from the Hebrew and Greek

### Requirement: Switch Grammar
The app SHALL switch Grammar on and off from the top bar of the Reader and from Settings, and both SHALL show the same saved setting. Switching it on SHALL also switch Study marks on.

#### Scenario: Study marks were off
- **WHEN** Study marks are off and the user presses Grammar
- **THEN** both are on and the verbs show their lines

#### Scenario: Study marks switched off
- **WHEN** Grammar is on and the user turns Study marks off
- **THEN** the text is clean, and turning Study marks on again brings the grammar lines back

### Requirement: No grammar data
When no verb on show has a known code, the Grammar button SHALL be dimmed, and pressing it SHALL name the versions that have no grammar data without changing a setting.

#### Scenario: ASV
- **WHEN** the ASV is shown alone and the user presses Grammar
- **THEN** a message says the ASV has no grammar data here

### Requirement: Change the marks
The user SHALL be able to choose the line shape and colour for each tense, mood, form and stem, switch any of them off, tint passive and middle verbs, colour nouns by gender and number, and swap which of tense and mood the shape shows. The text and the key SHALL follow at once, and the choice MUST still be there after a restart.

#### Scenario: New colour for commands
- **WHEN** the user picks another colour for the imperative
- **THEN** every command on show and the key use that colour

#### Scenario: One mood switched off
- **WHEN** the user switches participles off
- **THEN** participles keep the plain line and leave the key

### Requirement: Ready-made and saved sets
The app SHALL offer STEP's ready-made sets (aspect, tense, 2019 colours, gender and number, imperatives only, main and supporting verbs), let the user save the current marks under a name, and reset to aspect.

#### Scenario: Save and return
- **WHEN** the user saves a set, picks another and then picks the saved one
- **THEN** the marks are as they were saved

### Requirement: Custom colour
The colour picker SHALL offer tested swatches and a custom colour, and SHALL warn when a custom colour is hard to see on the light or dark page.

#### Scenario: Faint colour
- **WHEN** the user types a colour under 3:1 contrast on the light page
- **THEN** the picker says it is hard to see there and still lets the user keep it
