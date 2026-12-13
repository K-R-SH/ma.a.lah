# Proposal

## Why

Reading a chapter and moving around is the core of the app. This is the first thing a user sees, and it ties together module reading, keys and the document model.

## What Changes

- Show a chapter of any installed Bible, including verse numbers, headings, notes and poetry.
- Navigate by book, chapter, verse and by typed reference.
- Show two or more versions side by side with verses lined up.

Out of scope: search, word study, interlinear display, notes and bookmarks, mobile layouts.

Milestone: M2.

## Capabilities

### New Capabilities
- `chapter-reading`: showing a chapter from an installed Bible.
- `reference-navigation`: moving to a place by choosing or typing it.
- `parallel-view`: showing several versions side by side.

### Modified Capabilities

## Impact

- React screens, and Tauri commands that return document trees.
- Depends on the M1 changes.
