# module-maintenance Specification

## Purpose

Keep the installed module library current.

## Requirements

### Requirement: Offer an update
The app SHALL mark an installed module as having an update when its repository lists a higher `Version`, where a missing `Version` counts as 1.0 and parts are compared as numbers.

#### Scenario: Newer version
- **WHEN** version 2.10 is listed and 2.9 is installed
- **THEN** the module is marked and the offer names the repository

#### Scenario: Same or older version
- **WHEN** the listed version is the same or lower
- **THEN** no update is offered

### Requirement: Update a module
The app SHALL replace the old version when the user accepts, included and required modules too, and rebuild its search index. At every moment after a restart the module MUST be either the complete old version or the complete new one.

#### Scenario: Update accepted
- **WHEN** the user accepts an update
- **THEN** the new version opens and its search index is rebuilt

#### Scenario: Failed update
- **WHEN** the download or the replacement fails
- **THEN** the old version is still installed and opens

#### Scenario: App closed during the replacement
- **WHEN** the app stops while files are being replaced
- **THEN** at the next start the module is complete, old or new

### Requirement: Removal cleans up
Removing a module SHALL also delete its search index.

#### Scenario: Remove a Bible
- **WHEN** the user removes an indexed Bible
- **THEN** its index files are deleted
