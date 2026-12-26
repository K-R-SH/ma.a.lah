# module-library Specification

## Purpose

Say where modules are kept, list them, include the first ones with the app, and decide which can be removed.

## Requirements

### Requirement: Library location and listing
The app SHALL keep modules in a `modules` folder inside its own data folder, and the library MUST list every module found there with its name, kind (Bible, commentary, lexicon, other), language and licence line. The list MUST be grouped by kind, and a kind with no modules MUST NOT show a group.

#### Scenario: List the library
- **WHEN** the Library screen opens
- **THEN** each installed module is shown with its name, kind, language and licence line

### Requirement: Modules included with the app
On the first start the app SHALL install the modules that come with it: the Berean Standard Bible and the Strong's Greek and Hebrew lexicons. Installation MUST NOT leave a half-installed module if it is interrupted, and MUST NOT run again for a module the user has removed.

#### Scenario: First start
- **WHEN** the app starts for the first time
- **THEN** the library lists the BSB, Strong's Greek and Strong's Hebrew, each marked as included

#### Scenario: Interrupted installation
- **WHEN** the app is closed while it is installing an included module
- **THEN** at the next start the module is either complete or absent, and the missing one is installed again

#### Scenario: User removed an included Bible
- **WHEN** the user removed the BSB while another Bible is installed, and the app restarts
- **THEN** the BSB is not installed again

### Requirement: Required modules
The Strong's lexicons SHALL be marked required and MUST NOT be removable.

#### Scenario: Try to remove a lexicon
- **WHEN** the user tries to remove Strong's Greek
- **THEN** nothing is removed, and the Remove control is disabled with the reason "required by the app"

### Requirement: Keep at least one Bible
The app SHALL allow a Bible to be removed, included ones too, only while another Bible remains installed.

#### Scenario: Remove with another Bible present
- **WHEN** two Bibles are installed and the user removes one
- **THEN** the removed Bible disappears from the library and its files are deleted

#### Scenario: Remove the last Bible
- **WHEN** one Bible is installed and the user tries to remove it
- **THEN** nothing is removed, and the Remove control is disabled with the reason "the app needs at least one Bible"

### Requirement: The rules are not only in the UI
The removal rules MUST be enforced in the core library, so a call that skips the UI is refused in the same way.

#### Scenario: Direct call
- **WHEN** a command to remove the last Bible is sent without the UI
- **THEN** it fails with the code `last_bible` and nothing is removed
