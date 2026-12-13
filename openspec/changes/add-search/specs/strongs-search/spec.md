# Spec Delta

## Purpose
Find every verse that contains a given Strong's number.

## ADDED Requirements

### Requirement: Search by Strong's number
The app SHALL find all verses of a Bible that contain a given Strong's number, as an exact match on the number.

#### Scenario: One number
- **WHEN** the user searches Strong's number G26
- **THEN** every verse with G26 is listed and no verse with a different number is listed

### Requirement: Bibles without Strong's data
If the chosen Bible has no Strong's data, the app SHALL say so instead of returning an empty list.

#### Scenario: Plain Bible
- **WHEN** the user searches by Strong's number in a Bible without that data
- **THEN** a message says the Bible has no Strong's data
