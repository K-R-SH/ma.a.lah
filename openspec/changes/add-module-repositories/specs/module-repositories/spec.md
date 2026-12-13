# Spec Delta

## Purpose
Let a user find and download modules from remote repositories.

## ADDED Requirements

### Requirement: Browse a repository
The app SHALL load the list of modules a remote repository offers, and show each module's name, language, category and size.

#### Scenario: Repository reachable
- **WHEN** the user opens a repository
- **THEN** its modules are listed

#### Scenario: Repository unreachable
- **WHEN** the repository cannot be reached
- **THEN** a message says so, and installed modules stay usable

### Requirement: Download a module
The app SHALL download a chosen module with progress, let the user cancel, and make the module usable when the download ends.

#### Scenario: Download completes
- **WHEN** a download finishes
- **THEN** the module appears in the library and opens

#### Scenario: Cancel
- **WHEN** the user cancels a download
- **THEN** no partial module remains in the library

### Requirement: Several repositories
The app SHALL keep a list of repositories that the user can add to and remove from, and SHALL remember it between runs.

#### Scenario: Add a repository
- **WHEN** the user adds a repository and restarts the app
- **THEN** the repository is still listed

### Requirement: Safe handling of downloads
Downloads MUST be extracted with the same path checks as imports, and all network work SHALL run in Rust off the UI thread.

#### Scenario: Archive with escaping path
- **WHEN** a downloaded archive has an entry that would leave the module folder
- **THEN** the install fails and nothing is written outside the module folder
