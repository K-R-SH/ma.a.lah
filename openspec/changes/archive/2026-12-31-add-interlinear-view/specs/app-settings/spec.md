## ADDED Requirements

### Requirement: Keep the interlinear lines
The app SHALL keep which interlinear lines are on. Dictionary form and transliteration are on by default; grammar code is off.

#### Scenario: Survives a restart
- **WHEN** the user turns the grammar code line on and restarts the app
- **THEN** the line is on

#### Scenario: Broken value
- **WHEN** the saved value is not a list of known lines
- **THEN** the defaults are used and the other settings are kept
