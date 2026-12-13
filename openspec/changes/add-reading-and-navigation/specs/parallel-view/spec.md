# Spec Delta

## Purpose
Compare translations by showing several Bibles side by side.

## ADDED Requirements

### Requirement: Side by side versions
The app SHALL show two or more installed Bibles for the same place side by side.

#### Scenario: Two versions
- **WHEN** the user adds a second version to the view
- **THEN** both versions show the same chapter next to each other

### Requirement: Verse alignment across numbering systems
Verses SHALL line up across versions even when the versions use different versification, using the verse mapping.

#### Scenario: Different numbering
- **WHEN** two versions number a psalm differently
- **THEN** corresponding verses are shown side by side, and verses with no counterpart show as empty
