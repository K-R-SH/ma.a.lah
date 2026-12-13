# Spec Delta

## Purpose
Show verses related to the verse being read.

## ADDED Requirements

### Requirement: Cross-references for a verse
The app SHALL show the cross-references available for a verse from installed data, and let the user open each one.

#### Scenario: Verse with references
- **WHEN** the user opens the cross-references of a verse that has some
- **THEN** the related verses are listed, and selecting one opens it

#### Scenario: Verse without references
- **WHEN** the verse has no cross-references
- **THEN** the panel says there are none
