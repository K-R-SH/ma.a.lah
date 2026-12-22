# module-import Specification

## Purpose

Let a user add modules they already have, from a folder or a zip file, so the app works with no network.

## Requirements

### Requirement: Import from a folder or archive
The app SHALL import the modules found in a folder or zip file that the user chooses, and imported modules MUST appear in the module library and open.

#### Scenario: Zip with one module
- **WHEN** the user imports a zip file containing one valid module
- **THEN** the module appears in the library and can be opened

#### Scenario: Folder with several modules
- **WHEN** the user imports a folder containing several valid modules
- **THEN** each of them appears in the library

### Requirement: Modules already installed or unsupported
A module that is already in the library, or that the app cannot read, SHALL be skipped and reported with its reason, and the other modules in the same source MUST still be imported.

#### Scenario: Module already installed
- **WHEN** the user imports a zip file with one new module and one that is already installed
- **THEN** the new module is added, the other is reported as already installed, and the installed one is unchanged

### Requirement: Invalid input changes nothing
If the chosen file or folder is corrupt, unsupported or has no modules, the app SHALL show an error that says why and MUST leave the library as it was.

#### Scenario: Corrupt archive
- **WHEN** the user imports a damaged zip file
- **THEN** an error is shown and no partial module is left in the library

### Requirement: Safe extraction
Extraction MUST NOT write outside the module folder, whatever paths the archive entries contain.

#### Scenario: Path escaping the folder
- **WHEN** an archive entry has a path that would leave the module folder
- **THEN** the import is rejected and nothing is written outside the module folder

### Requirement: Restricted modules
Importing a module that needs a cipher key or has licence terms SHALL succeed, and the library SHALL show that a key is needed or a licence applies.

#### Scenario: Module that needs a key
- **WHEN** a module whose configuration declares a cipher key is imported
- **THEN** it appears in the library marked as needing a key

### Requirement: Responsive import
Import work SHALL run in Rust off the UI thread, and the UI SHALL stay responsive and show progress.

#### Scenario: Large archive
- **WHEN** a large archive is imported
- **THEN** the UI keeps responding and progress is shown until the import ends
