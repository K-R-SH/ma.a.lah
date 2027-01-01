# step-lexicons Specification

## Purpose

STEP's Greek and Hebrew lexicon data, built into the app so word study works without extra downloads.

## Requirements

### Requirement: STEP entry for a number
The app SHALL show, for a Strong's number, STEP's gloss, headword in its own script, transliteration and definition from TBESG or TBESH, credited to STEP Bible (CC BY 4.0), and MUST NOT reword the source text.

#### Scenario: Greek number
- **WHEN** the user opens G26 with the STEP lexicon chosen
- **THEN** the gloss "love", ἀγάπη, agapē and the definition are shown with the source named

#### Scenario: Hebrew number without permission for BDB
- **WHEN** the user opens H2896 and TBESH meanings are not included
- **THEN** STEP's gloss, word and transliteration are shown, and the meaning comes from the installed Strong's Hebrew, named as its source

### Requirement: Several senses
The app SHALL list every sense STEP gives for the base number, each with its gloss, in STEP's order, and MUST NOT choose among them by guessing.

#### Scenario: One number, two people
- **WHEN** the user opens G2424
- **THEN** the senses for Jesus and for Joshua are both listed
