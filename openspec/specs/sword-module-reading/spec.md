# sword-module-reading Specification

## Purpose
Read installed SWORD modules (Bibles, commentaries, dictionaries) and return their configuration and raw text, with results matching Java JSword.

## Requirements

### Requirement: Module discovery
The library SHALL list the modules found under a module root, reporting for each its id, category, language, versification system, markup type and declared features.

#### Scenario: Root with several modules
- **WHEN** the module root contains configuration files for a Bible, a commentary and a dictionary
- **THEN** the list contains exactly those modules, and each module's reported values equal the recorded Java output

#### Scenario: Empty root
- **WHEN** the module root has no module configuration files
- **THEN** the list is empty and no error is raised

### Requirement: Module configuration parsing
The library SHALL parse module configuration files, including repeated keys and values continued over several lines, and SHALL keep keys it does not recognise.

#### Scenario: Continued value
- **WHEN** a configuration value continues over several lines
- **THEN** the parsed value contains the joined text as Java JSword reports it

#### Scenario: Unknown key
- **WHEN** a configuration file contains a key the library does not use
- **THEN** the key and its value remain available to callers

#### Scenario: Configuration that is not UTF-8
- **WHEN** a configuration file is not valid UTF-8 (for example Latin-1 or Windows-1252)
- **THEN** the module is still listed, with the declared encoding or a documented fallback, and a warning is recorded; the module is never skipped silently

### Requirement: Block files follow the module's block type
The library SHALL choose the data files to read from the module's declared block type and MUST ignore files of the other kind that sit in the same folder.

#### Scenario: Stray block files
- **WHEN** a module's folder holds both book-level and chapter-level data files and the configuration declares one block type
- **THEN** only the files for the declared type are read, and the text equals the recorded Java output

### Requirement: Bible text reading
The library SHALL return the raw text of a verse from raw (uncompressed) and compressed Bible modules, and the returned bytes MUST equal those returned by Java JSword for the same module and verse.

#### Scenario: Verse from a compressed module
- **WHEN** a verse is requested from a compressed Bible module
- **THEN** the raw text equals the recorded Java output for that verse

#### Scenario: Verse from a raw module
- **WHEN** a verse is requested from a raw Bible module
- **THEN** the raw text equals the recorded Java output for that verse

#### Scenario: Chapter heading or introduction
- **WHEN** the entry for a book or chapter heading, or an introduction, is requested (verse number 0)
- **THEN** that entry's own text is returned, or an empty text if it has none, and never the text of verse 1

#### Scenario: Invalid bytes in text
- **WHEN** a verse's bytes are not valid in the module's declared encoding
- **THEN** the raw bytes are returned unchanged and the decoded text uses a documented replacement rule; no verse is dropped or reordered

#### Scenario: Empty verse
- **WHEN** a verse exists in the versification but has no text in the module
- **THEN** an empty text is returned and no error is raised

### Requirement: Commentary and dictionary reading
The library SHALL return entries from commentary and dictionary modules by key, and the returned bytes MUST equal those returned by Java JSword.

#### Scenario: Dictionary entry
- **WHEN** a dictionary entry is requested by its key
- **THEN** its raw text equals the recorded Java output

#### Scenario: Standard dictionary layout
- **WHEN** a dictionary's configuration gives a data path that is a file prefix (for example `./modules/lexdict/zld/strongsgreek/dict`)
- **THEN** the library reads the index and data files with that prefix, for both compressed and raw dictionaries, and the entries equal the recorded Java output

#### Scenario: Unknown dictionary key
- **WHEN** a key is requested that the dictionary does not contain
- **THEN** the result states that the key was not found

### Requirement: Storage independence
The library MUST read module files only through a storage interface and SHALL NOT depend on a particular filesystem, window system or Tauri.

#### Scenario: In-memory storage
- **WHEN** the module files are supplied by an in-memory storage implementation
- **THEN** discovery and reading give the same results as with files on disk

### Requirement: Restricted modules
The library SHALL report that a module needs a cipher key and SHALL NOT return undecoded text for it as if it were readable.

#### Scenario: Module that needs a key
- **WHEN** a module's configuration declares a cipher key and none is supplied
- **THEN** discovery reports the requirement and reading returns an error saying a key is needed

### Requirement: Damaged modules
The library SHALL return an error that names the module and the file for missing or damaged data, and MUST NOT panic.

#### Scenario: Truncated data file
- **WHEN** a module's data file is shorter than its index expects
- **THEN** reading returns an error naming the module and file
