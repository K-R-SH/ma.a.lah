# Spec Delta

## Purpose
Show a chapter from an installed Bible, offline, with the formatting the module carries.

## ADDED Requirements

### Requirement: Show a chapter
The app SHALL show any chapter of an installed Bible with correct text and verse numbers.

#### Scenario: Open a chapter
- **WHEN** the user opens John 3 in an installed Bible
- **THEN** the chapter text and its verse numbers are shown and match the module's content

### Requirement: Structure and formatting
The app SHALL show headings, notes, poetry lines and indentation, words of Jesus and divine names as the module marks them, and the output MUST match the reference screenshots recorded from STEP for the test passages.

#### Scenario: Poetry
- **WHEN** a psalm is shown
- **THEN** poetry lines and their indentation are shown as in the reference

### Requirement: Works offline
Reading SHALL NOT need a network connection once modules are installed.

#### Scenario: No network
- **WHEN** the device has no network
- **THEN** all installed Bibles open and display normally

### Requirement: Fast chapter display
A chapter SHOULD appear within 100 milliseconds of the request once the module is open, and opening a module MUST NOT load the whole module into memory.

#### Scenario: Large module
- **WHEN** a large module is opened and a chapter requested
- **THEN** the chapter appears within the target time and memory use stays well below the module's size
