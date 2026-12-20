# Proposal

## Why

Without a way to get modules into the app, the reading MVP has nothing to show. Importing from a folder or zip the user already has is the smallest step that works offline, and it comes before any download feature.

## What Changes

- Import modules from a folder or a zip file the user chooses.
- Extraction is safe and happens in Rust, off the UI thread.
- Errors leave the library unchanged.

Out of scope: downloading from remote repositories and updating modules (see `add-module-repositories`), other file formats, decrypting restricted modules.

Milestone: M2a.

## Capabilities

### New Capabilities
- `module-import`: adding modules to the library from a local folder or archive.

### Modified Capabilities

## Impact

- The import code in `step-core` (`Library::import`), a Tauri command and file dialogs in `src-tauri`, and the Library screen.
- Needs the module library location decided per platform (see ADR 0001 on the storage interface).
