# Tasks

## 1. step-core
- [x] 1.1 Crate `step-core` in the workspace (MIT-0, as the licence table says; it uses `jsword-rs` as a library), no Tauri in its dependency tree
- [x] 1.2 Settings: types, defaults, versioned JSON file, atomic write, unreadable file moved to `settings.json.bad`
- [x] 1.3 Library: list installed modules through `jsword-rs` (name, kind, language, size, licence line, `included`, `canRemove` and reason)
- [x] 1.4 Library: install missing bundled modules on start (temporary folder, then rename), record removed ones
- [x] 1.5 Library: remove a module with the rules (lexicons required, last Bible kept), and leave no part of it behind
- [x] 1.6 DTO types with `ts-rs`, and a test that the checked-in TypeScript is current

## 2. src-tauri
- [ ] 2.1 Tauri 2 app crate with window settings (minimum size, title), resource folder and capabilities limited to what the commands need
- [ ] 2.2 Commands `get_settings`, `set_settings`, `list_modules`, `remove_module`, `app_info`, with `{ code, message }` errors
- [ ] 2.3 Pass the data and config folders to `step-core`, and run first-start installation off the UI thread with progress events

## 3. app (React)
- [ ] 3.1 Vite, TypeScript strict, Tailwind and shadcn/ui set up; Biome and `tsc` in the project
- [ ] 3.2 Tokens from the design system as CSS variables, light and dark sets, fonts
- [ ] 3.3 Shell as in the UI design: sidebar with its five items (Search and Notes greyed out), tab bar under 640 px, hash router, empty Reader frame
- [ ] 3.4 Settings screen as in the design (theme Light, Dark and System; text size; red letters, verse numbers, study marks; Help card), with the live preview, applied at once through TanStack Query
- [ ] 3.5 Library screen: list, kind and licence line, "Included" and "Required" marks, Remove with the reason it may be disabled (Import button stays disabled until `add-module-import`)
- [ ] 3.6 Help page and its table of contents, opened from a Help card in Settings
- [ ] 3.7 Keyboard, focus and screen reader checks of the shell; reduced motion
- [ ] 3.8 Component and screen tests with the IPC layer replaced by a fake

## 4. Bundled modules
- [ ] 4.1 Read the About and copyright text of the BSB, StrongsGreek and StrongsHebrew files; record the result in `THIRD-PARTY-NOTICES.md` and the ADR
- [ ] 4.2 `bundled.json` and a script that builds the resource folder from complete modules kept outside the repository (the files themselves are not committed)
- [ ] 4.3 Measure the installer size with and without the modules

## 5. CI and docs
- [x] 5.1 CI: `cargo build -p step-core -p jsword-rs` with no Tauri, plus `cargo tree` check
- [ ] 5.2 CI: front end (Biome, `tsc`, tests), and a Tauri build on Linux with its system packages
- [ ] 5.3 Docs: architecture page (the layout stops being "Proposed"), milestones page, testing page (the app now ships modules)
