# Proposal

## Why

Read SWORD modules that are locked with a cipher key, when the user has the key.

Today a locked module gives `Error::KeyNeeded` and a key gives `Error::Unsupported`, as the `add-sword-module-reading` spec asks. Start when a user needs a locked module.

## What Changes

- Decipher block and entry data with a CipherKey
- Golden test on a small enciphered module built for the test
- Reading with a wrong key fails with a clear error

Out of scope: anything not listed above.

Milestone: Deferred.

## Capabilities

### New Capabilities

### Modified Capabilities
- `sword-module-reading`: one added requirement (see the delta spec).

## Impact

- Part of the `jsword-rs` crate (or CI, for `add-golden-tests-in-ci`).
- Only a stub: a proposal, one delta spec and tasks; no `design.md` yet.
