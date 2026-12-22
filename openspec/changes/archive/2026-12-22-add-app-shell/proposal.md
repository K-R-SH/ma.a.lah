# Proposal

## Why

Nothing above `jsword-rs` exists yet. There is no `step-core` crate, no Tauri app and no React project, so no M2 change has a place to put its screens or its commands. Every later M2a change (import, reading, navigation, parallel view) needs the same base: a window, a navigation rail, a theme, saved settings and a module library with the first modules already in it. Building that base once, and keeping it small, lets the later changes stay about their own feature.

## What Changes

- Create the `step-core` crate (no Tauri, no UI) with two things in it: the module **library** (where modules live, what is installed, which ones are included with the app) and the **settings** store.
- Create `src-tauri`, a thin Tauri 2 app that only turns UI calls into `step-core` calls.
- Create `app/`, the React front end: Vite, TypeScript, Tailwind, shadcn/ui and TanStack Query, with the design system's tokens, a left navigation rail, and the Reader, Library, Settings and Help screens. The Reader screen is an empty frame here; `add-reading-and-navigation` fills it.
- Ship the Berean Standard Bible and the Strong's Greek and Hebrew lexicons with the app and install them into the library on first start ([ADR 0009](/docs/adr/0009-ship-bsb-and-strongs-lexicons)).
- Settings: theme, text size, red letters, verse numbers and study marks (the line below Strong's words), saved to a file and applied at once.
- A short static help page, with no editor and no tour.
- CI: build the core crates without Tauri (ADR 0001), and check the front end (Biome, `tsc`, tests).

Out of scope: importing modules (see `add-module-import`), showing a chapter, navigation and parallel view (see `add-reading-and-navigation`), word study, search, repositories, interface translations, installers, code signing and auto-update, and the phone layout (M4). A narrow window must still work, because the design is touch-friendly from the start ([ADR 0002](/docs/adr/0002-desktop-first-milestones)).

Milestone: M2a.

## Capabilities

### New Capabilities
- `app-shell`: the window, the navigation between screens, the theme and the help page.
- `app-settings`: reading preferences that are saved and applied at once.
- `module-library`: where modules are kept, listing them, the modules that come with the app, and the rules for removing one.

### Modified Capabilities

## Impact

- New crates and folders: `crates/step-core`, `src-tauri`, `app`. The Cargo workspace gains two members.
- New CI jobs: core crates without Tauri, and the front end.
- Decides the library location for every platform, which `add-module-import` needs.
- The app size grows by the size of the bundled modules (to be measured in task 4.3).
- The docs say "the app ships no modules" in two places; they change with [ADR 0009](/docs/adr/0009-ship-bsb-and-strongs-lexicons).
