## ADDED Requirements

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

#### Scenario: BSB
- **WHEN** the BSB is shown alone and the user presses Grammar
- **THEN** a message says the BSB has no grammar data here
