# Proposal

## Why

Reading a chapter and moving around is the core of the app. It is the first thing a user sees, and it ties together module reading, keys, versification and the document model. The shell and the import already exist, so the Reader is the next thing a person misses.

## What Changes

- Show a chapter of any installed Bible, including verse numbers, headings, notes, poetry and words of Jesus, with the reading options that Settings already stores (text size, red letters, verse numbers, Study marks).
- Go to the previous and next chapter (across book boundaries), by buttons at the top and the end of a chapter and by the keyboard.
- Navigate by book, chapter and verse and by typed reference (`Jn 3:16`), in a dialog on desktop.
- Show two to four versions side by side with verses lined up through the verse mapping, in a resizable split (shadcn Resizable). The number of panes that fit depends on the window width.
- Remember the last place and the chosen versions between runs.

**Needs your decision (see design.md, "Open questions"):** the stub of this change also promised the phone chapter circle (a disc you press and drag to change chapter, tucked away while you scroll). The design docs list every phone layout, including that circle, under **M4**. This plan keeps the circle out of M2a and gives the same function with Previous and Next buttons that work at every width. If you want the circle in M2a, it becomes a fourth PR.

Out of scope: search, word study (tapping a word does nothing yet; M2b), interlinear display, notes and bookmarks, grammar colours (M3), the phone-only layouts and gestures (M4), reading commentaries, dictionaries and other module types, restricted (key-needing) modules.

Milestone: M2a.

## Capabilities

### New Capabilities
- `chapter-reading`: showing a chapter from an installed Bible.
- `reference-navigation`: moving to a place by choosing or typing it.
- `parallel-view`: showing several versions side by side.

### Modified Capabilities

## Impact

- `step-core`: a new `reading` area (chapter, book list, reference, parallel, last place) and a cache of open modules in `Library`.
- `src-tauri`: five read-only commands and two for the remembered place. No new capability permission.
- `app`: Reader, Navigate dialog and Parallel screens, the document renderer, hooks and the fake `Api`.
- `jsword-rs`: no change planned. It already has everything needed; if the plan meets a gap, it is added there as its own small change.
- Docs: a rendering-rules table (from `default.xsl`) and updates to the architecture and screens pages.
- Depends on the M1 changes, `add-app-shell` and `add-module-import` (all merged).
