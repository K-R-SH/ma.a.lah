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
- To be written when the change starts.

### Modified Capabilities

## Impact

- Part of the `jsword-rs` crate (or CI, for `add-golden-tests-in-ci`).
- Only a stub: no `design.md` or spec yet.
