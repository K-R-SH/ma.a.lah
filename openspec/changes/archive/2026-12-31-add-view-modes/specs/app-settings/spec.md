## ADDED Requirements

### Requirement: Keep the version reference switch
The app SHALL keep the Version reference switch with the reading settings. It is off by default.

#### Scenario: Survives a restart
- **WHEN** the user turns it on and restarts the app
- **THEN** it is on

#### Scenario: Older settings file
- **WHEN** the settings file has no value for it
- **THEN** it is off and the other settings are kept
