# module-repositories Specification

## Purpose

Let a user find and download modules from remote repositories.

## Requirements

### Requirement: Network only on request
The app SHALL use the network only when the user refreshes or first opens a repository, checks for updates, or starts a download, and SHALL show a notice about the risk before the first such request.

#### Scenario: Start and read
- **WHEN** the app starts and the user reads, searches and opens the Library
- **THEN** no network request is made

#### Scenario: First request
- **WHEN** the user asks for something that needs the network for the first time
- **THEN** the notice is shown, and nothing is sent unless the user continues

### Requirement: Secure transport
The app SHALL use HTTPS only, and MUST refuse a repository address or a redirect that is not HTTPS.

#### Scenario: Plain address
- **WHEN** the user adds a repository with an `http://` or `ftp://` address
- **THEN** it is not added and a message says why

### Requirement: Repository list
The app SHALL offer CrossWire and eBible.org turned on and CrossWire Beta turned off, SHALL let the user turn repositories on and off and add and remove their own, and SHALL remember the list between runs.

#### Scenario: Add a repository
- **WHEN** the user adds a repository and restarts the app
- **THEN** the repository is still listed

### Requirement: Browse a repository
The app SHALL list the Bibles and lexicons a repository offers, each with its name, kind, language, version, size and licence line, filtered by language and by text.

#### Scenario: Repository reachable
- **WHEN** the user opens a repository
- **THEN** its Bibles and lexicons are listed

#### Scenario: Repository unreachable with a saved list
- **WHEN** the repository cannot be reached and was fetched before
- **THEN** the saved list is shown with its date and a message, and installed modules stay usable

#### Scenario: Module the app cannot read
- **WHEN** a listed module needs a key or uses a format the app cannot read
- **THEN** it is marked with the reason and cannot be downloaded

### Requirement: Download a module
The app SHALL download a chosen module with progress, let the user cancel, and make the module usable when the download ends.

#### Scenario: Download completes
- **WHEN** a download finishes
- **THEN** the module appears in the library and opens

#### Scenario: Cancel
- **WHEN** the user cancels a download
- **THEN** no partial module remains in the library and the partial file is deleted

#### Scenario: Connection lost
- **WHEN** the connection fails during a download
- **THEN** a message says so and the library is unchanged

### Requirement: Safe handling of downloads
Downloads MUST be extracted with the same path and size checks as imports, a package MUST contain exactly the module asked for, and all network work SHALL run in Rust off the UI thread.

#### Scenario: Archive with escaping path
- **WHEN** a downloaded archive has an entry that would leave the module folder
- **THEN** the install fails and nothing is written outside the module folder

#### Scenario: Other module in the package
- **WHEN** a package holds a module other than the one asked for
- **THEN** nothing is installed
