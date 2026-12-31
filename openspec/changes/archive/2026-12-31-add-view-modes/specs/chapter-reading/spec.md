## ADDED Requirements

### Requirement: Version reference
With the Version reference switch on, each line of the interleaved view SHALL name its version and the full reference in that version's own numbering (STEP, `XVRef`: `(ESV: John 3:16)`). The switch MUST NOT change the other views.

#### Scenario: Interleaved
- **WHEN** the switch is on and the KJV and ASV are interleaved at John 3:16
- **THEN** the lines name "(KJV: John 3:16)" and "(ASV: John 3:16)"

#### Scenario: Different numbering
- **WHEN** a version numbers the verse differently from the first
- **THEN** its line names its own chapter and verse

#### Scenario: Columns
- **WHEN** the switch is on and the versions are in columns
- **THEN** the columns look as they do with the switch off
