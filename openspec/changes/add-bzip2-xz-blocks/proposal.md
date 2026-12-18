# Proposal

## Why

Read modules whose blocks are compressed with BZIP2 or XZ.

Today these give `Error::Unsupported`. None of the chosen modules use them. Start when a module on the list needs them.

## What Changes

- BZIP2 and XZ block decompression behind the storage interface
- Golden test on a module of each kind
- Check the dependencies build for iOS, Android and the web

Out of scope: anything not listed above.

Milestone: Deferred.

## Capabilities

### New Capabilities

### Modified Capabilities
- `sword-module-reading`: one added requirement (see the delta spec).

## Impact

- Part of the `jsword-rs` crate (or CI, for `add-golden-tests-in-ci`).
- Only a stub: a proposal, one delta spec and tasks; no `design.md` yet.
