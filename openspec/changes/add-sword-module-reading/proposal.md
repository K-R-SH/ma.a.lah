# Proposal

## Why

Every feature starts with getting verse and entry text out of installed SWORD modules. Milestone M1 needs a Rust library (`jsword-rs`) that does this with output identical to Java JSword, so the rest of the app can be built and tested on top of it.

## What Changes

- New Rust crate `jsword-rs` with module discovery and configuration parsing.
- Readers for Bible text (raw and compressed), commentaries and dictionaries.
- All file access goes through a storage interface, so the crate has no desktop-only assumptions.
- Modules that need a cipher key are reported, not decoded.

Out of scope: markup parsing (see `add-document-model`), verse keys and versification (see `add-versification-and-keys`), module import and download (M2 and M3), general book and devotion modules, search, any UI.

Milestone: M1.

## Capabilities

### New Capabilities
- `sword-module-reading`: discovering installed modules, parsing their configuration, and reading raw verse and entry text through a storage interface.

### Modified Capabilities

## Impact

- New crate `crates/jsword-rs` (no Tauri dependency, see ADR 0001).
- Golden test data recorded from Java JSword on a chosen set of modules.
- Legal: derived from LGPL-2.1 code, notices kept.
