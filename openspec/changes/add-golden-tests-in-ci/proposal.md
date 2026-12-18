# Proposal

## Why

Run the module-reading golden tests in CI, so a change cannot break parity unnoticed.

CI runs only the tests that need no module files; the tests that read modules are skipped. Moved from `add-sword-module-reading` (task 4.3).

## What Changes

- Decide how CI gets module files (a private bundle kept as a secret, or modules that may be redistributed)
- Run the golden tests with `JSWORD_RS_REQUIRE_GOLDEN=1` in `.github/workflows/jsword-rs.yml`
- Add a check that fails when a golden file changes without a note

Out of scope: anything not listed above.

Milestone: M2.

## Capabilities

### New Capabilities
- To be written when the change starts.

### Modified Capabilities

## Impact

- Part of the `jsword-rs` crate (or CI, for `add-golden-tests-in-ci`).
- Only a stub: no `design.md` or spec yet.
