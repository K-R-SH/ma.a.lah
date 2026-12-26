## MODIFIED Requirements

### Requirement: Reading settings
The app SHALL keep these settings: theme (light, dark or system), text size from 14 to 28 px with a default of 19, red letters, verse numbers, study marks (a 2px line below each word that has Strong's data), headings, verses on separate lines, version reference, grammar colours and the dyslexia-friendly font. With study marks and grammar colours off the page is clean text. A change MUST take effect at once and MUST still be there after a restart.

#### Scenario: Change survives a restart
- **WHEN** the user sets the text size to 22 and restarts the app
- **THEN** the text size is 22

#### Scenario: Live preview
- **WHEN** the user moves the text-size slider
- **THEN** the preview text on the Settings screen changes size while the slider moves

### Requirement: Defaults
When the settings file is missing, or a setting is missing from it, the app SHALL use the default for that setting. Headings are on by default; verses on separate lines, version reference, grammar colours and the dyslexia-friendly font are off.

#### Scenario: First start
- **WHEN** the app starts with no settings file
- **THEN** the theme is System, the text size is 19, and red letters, verse numbers and headings are on

#### Scenario: Settings file from an earlier version
- **WHEN** the app reads a settings file without the new settings
- **THEN** the saved settings are kept and the new ones have their defaults
