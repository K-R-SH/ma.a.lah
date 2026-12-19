# Proposal

## Why

The tests that read module files compare Rust with Java JSword, which is the point of the port. They were skipped in CI because the modules were not in the repository, so a change could break parity without anyone noticing until someone ran them by hand.

## What Changes

- Commit small fixtures in `crates/jsword-rs/tests/fixtures`: a few chapters or entries of modules that may be redistributed (public domain, CC0, or CC BY with credit), and synthetic modules with invented text for what the real ones do not cover (NRSV numbering, LZSS, zText4, RawText in Windows-1252, a link entry, empty New Testament files)
- Record what Java JSword reads from the fixtures in `crates/jsword-rs/tests/golden/fixtures`
- The module tests read the fixtures by default, so CI runs them; with `JSWORD_RS_MODULES` set they read the complete modules and the older goldens, as before
- A fixture tool (`examples/make_fixtures.rs`) writes them from the complete modules, the same every time
- Licences and credits for the excerpts in `THIRD-PARTY-NOTICES.md`
- CI fails a pull request that changes golden files or fixtures without adding a line to `tests/golden/CHANGES.md`

Out of scope: committing complete modules (the app still ships none), and modules whose own notes restrict use.

Milestone: M2.

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

- Tests and CI of the `jsword-rs` crate only (`skip_specs`: no change to what the crate does).
- About 3 MB of fixture files, most of them zero-filled index files.
- The rule "no SWORD modules in the repository" is narrowed to "none inside the app" (project decision, 2026-12-19). Only redistributable ones are committed, trimmed.
