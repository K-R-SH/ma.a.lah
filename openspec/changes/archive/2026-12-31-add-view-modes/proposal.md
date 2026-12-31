# Proposal

## Why

STEP can show several Bibles in more ways than side by side: stacked verse by verse, and with the differences between the texts marked. The app only has columns (Parallel). The M3 milestone lists these views and STEP's version reference switch.

## What Changes

- A **View** menu in the Reader's top bar: **Normal** (the text as today, columns in Parallel), **Interleaved** (each verse, then that verse in each version) and, from `add-interlinear-view`, **Interlinear**.
- **Show differences**: in Normal and Interleaved, words that differ from the first version are marked in the other versions of the same language.
- **Version reference** (off by default): in Interleaved, each line names its version and full reference, `(KJV: John 3:16)`, as STEP does where versions are stacked.
- The view and the differences choice are remembered and are part of the address.

Out of scope: phone layouts (M4), differences between more than one pair at a time (every version is compared with the first), STEP's "compare other versions of a verse" data for the ESV (see `design.md`), copy with options, printing.

Milestone: M3.

## Capabilities

### New Capabilities
- `view-modes`: the interleaved view and the marking of differences.

### Modified Capabilities
- `parallel-view`: versions can be added and removed in every view, and the window width limits only columns.
- `chapter-reading`: the version reference switch.
- `app-settings`: one new switch.

## Impact

- `step-core`: word differences and each cell's reference in the parallel chapter; `view` and `differences` in the reading state. No Tauri dependency.
- `app`: the top bar, Parallel, a new interleaved component, Settings, styles, generated types and the fake `Api`.
- No new dependency.
