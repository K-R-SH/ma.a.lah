# Proposal

## Why

Reading a chapter and moving around is the core of the app. This is the first thing a user sees, and it ties together module reading, keys and the document model.

## What Changes

- Show a chapter of any installed Bible, including verse numbers, headings, notes and poetry.
- Navigate by book, chapter, verse and by typed reference.
- Show two or more versions side by side with verses lined up, in a resizable split (shadcn Resizable): up to four versions in a desktop window and two on a phone, as in the design.
- On narrow windows, a compact chapter circle above the tab bar (a 48px disc that grows to 64px while pressed): press it and drag left or right to reveal the previous or next chapter. It tucks away while you scroll down and returns on scroll up, and the end of a chapter has Previous and Next buttons. The labels are tappable too, so the gesture is never the only way (proposed in the design docs, not yet confirmed).

Out of scope: search, word study, interlinear display, notes and bookmarks, mobile layouts.

Milestone: M2a.

## Capabilities

### New Capabilities
- `chapter-reading`: showing a chapter from an installed Bible.
- `reference-navigation`: moving to a place by choosing or typing it.
- `parallel-view`: showing several versions side by side.

### Modified Capabilities

## Impact

- React screens, and Tauri commands that return document trees.
- Depends on the M1 changes.
