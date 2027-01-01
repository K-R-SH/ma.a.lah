## ADDED Requirements

### Requirement: Lexicon picker
The word panel SHALL let the user choose, separately for Greek and Hebrew, between STEP Bible and each installed lexicon keyed by Strong's numbers, and SHALL remember the choice.

#### Scenario: Choose Strong's
- **WHEN** the user picks Strong's Greek and opens another Greek word
- **THEN** the entry is from Strong's Greek

#### Scenario: Chosen lexicon removed
- **WHEN** the chosen module is removed
- **THEN** STEP Bible's entry is shown

#### Scenario: Linked entry
- **WHEN** the chosen lexicon files a number as a link to a headword
- **THEN** the headword's entry is shown

### Requirement: Verse references in an entry
A verse reference in a definition SHALL be a link that shows that verse in the Bible being read.

#### Scenario: Follow a reference
- **WHEN** the user chooses "Mat.5.43" in an entry
- **THEN** the text shows Matthew 5:43 and the panel stays open
