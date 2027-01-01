# quick-lexicon Specification

## Purpose

The short lexicon card shown for a word while reading.

## Requirements

### Requirement: Quick lexicon popup
With Study marks on and the Quick lexicon setting on, the app SHALL show a popup with the word's gloss, original form, transliteration, number and short meaning on hover or keyboard focus, and on the first tap on a touch screen, and SHALL open the word panel on a click, Enter, second tap or "More".

#### Scenario: Hover
- **WHEN** the pointer rests on a tagged word
- **THEN** the popup appears, and moving the pointer into it keeps it open

#### Scenario: Touch
- **WHEN** the user taps a tagged word once, then again
- **THEN** the popup appears, then the word panel opens

#### Scenario: Switched off
- **WHEN** the setting is off and the user taps a tagged word
- **THEN** the word panel opens at once and no popup appears

#### Scenario: Dismiss
- **WHEN** the popup is open and the user presses Escape
- **THEN** it closes and focus stays where it was
