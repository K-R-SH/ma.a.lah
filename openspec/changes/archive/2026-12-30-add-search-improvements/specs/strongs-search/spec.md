## ADDED Requirements

### Requirement: Strong's search in several Bibles
The app SHALL search Strong's numbers in every chosen Bible that has Strong's data, list each verse once, and name the chosen Bibles that were skipped for lack of data.

#### Scenario: One Bible without data
- **WHEN** the KJV and a Bible without Strong's data are chosen and the user searches G26
- **THEN** the KJV's verses are listed and a note names the other Bible

#### Scenario: No chosen Bible has data
- **WHEN** none of the chosen Bibles has Strong's data
- **THEN** the screen says so instead of showing an empty list
