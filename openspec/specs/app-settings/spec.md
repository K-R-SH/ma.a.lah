# app-settings Specification

## Purpose

Keep reading preferences between runs, and apply a change as soon as the user makes it.

## Requirements

### Requirement: Reading settings
The app SHALL keep these settings: theme (light, dark or system), text size from 14 to 28 px with a default of 19, red letters, verse numbers, study marks (a 2px line below each word that has Strong's data), headings, verses on separate lines, grammar and the dyslexia-friendly font. With study marks off the page is clean text. A change MUST take effect at once and MUST still be there after a restart.

#### Scenario: Change survives a restart
- **WHEN** the user sets the text size to 22 and restarts the app
- **THEN** the text size is 22

#### Scenario: Live preview
- **WHEN** the user moves the text-size slider
- **THEN** the preview text on the Settings screen changes size while the slider moves

### Requirement: Defaults
When the settings file is missing, or a setting is missing from it, the app SHALL use the default for that setting. Headings are on by default; verses on separate lines, grammar and the dyslexia-friendly font are off.

#### Scenario: First start
- **WHEN** the app starts with no settings file
- **THEN** the theme is System, the text size is 19, and red letters, verse numbers and headings are on

#### Scenario: Settings file from an earlier version
- **WHEN** the app reads a settings file without the new settings
- **THEN** the saved settings are kept and the new ones have their defaults

### Requirement: Damaged settings file
If the settings file cannot be read, the app SHALL start with the defaults and MUST keep the unreadable file under another name instead of overwriting it.

#### Scenario: Corrupt file
- **WHEN** the settings file holds text that is not valid settings
- **THEN** the app starts with the defaults and the old file is kept as `settings.json.bad`

### Requirement: Values out of range
A text size outside 14 to 28 px SHALL be rejected with an error that names the allowed range, and MUST NOT change the saved size.

#### Scenario: Size too large
- **WHEN** a text size of 60 is submitted
- **THEN** the call fails with an error that names 14 to 28 and the saved size is unchanged

### Requirement: Keep the version reference switch
The app SHALL keep the Version reference switch with the reading settings. It is off by default.

#### Scenario: Survives a restart
- **WHEN** the user turns it on and restarts the app
- **THEN** it is on

#### Scenario: Older settings file
- **WHEN** the settings file has no value for it
- **THEN** it is off and the other settings are kept

### Requirement: Keep the interlinear lines
The app SHALL keep which interlinear lines are on. Dictionary form and transliteration are on by default; grammar code is off.

#### Scenario: Survives a restart
- **WHEN** the user turns the grammar code line on and restarts the app
- **THEN** the line is on

#### Scenario: Broken value
- **WHEN** the saved value is not a list of known lines
- **THEN** the defaults are used and the other settings are kept
