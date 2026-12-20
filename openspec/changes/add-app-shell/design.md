# Design

## Approach

**Layers.** `jsword-rs` (L1) is read by `step-core` (L2), which is called by `src-tauri` (L3), which is called by the React app (L4). Each layer knows only the one below ([architecture](/docs/architecture), [ADR 0001](/docs/adr/0001-core-crates-without-tauri)). `step-core` must build with no Tauri in its dependency tree. CI checks this with `cargo tree -p step-core -e normal` and a plain `cargo build`.

**Folders.**

```
crates/step-core/   library, settings, bundled-module manifest, DTOs for the UI
src-tauri/          Tauri 2 app: commands, window config, resources
app/                React front end (Vite, TypeScript, Tailwind, shadcn/ui, TanStack Query)
```

**Where files live.** `step-core` is given two folders by the shell and never asks the operating system itself: a data folder (modules, later indexes) and a config folder (`settings.json`). `src-tauri` supplies Tauri's `app_data_dir()` and `app_config_dir()`. Modules are read through the `Storage` trait of `jsword-rs` (`FsStorage` on the desktop), so a mobile or web build can pass something else. The module library is `<data>/modules/`, with the usual SWORD layout (`mods.d/`, `modules/`).

**The first modules.** The installer carries a resource folder with `bundled.json` and the three modules (BSB, StrongsGreek, StrongsHebrew). `bundled.json` lists, for each module, its name, kind, a SHA-256 of its files and whether it is required. On start, `step-core` installs every listed module that is missing from the library and has not been removed by the user. It copies into a temporary folder and renames it into place, so a crash leaves no half module. A module the user removed is recorded in the settings file (`removedBundled`) so it is not copied back at the next start.

**Removal rules.** The Strong's lexicons are required: they cannot be removed. A Bible, the included one too, can be removed while at least one other Bible remains. The rule lives in `step-core`, so the UI only shows the answer (`canRemove` and a reason) and is never the one that decides.

**Settings.** One JSON file with a `version` number. A missing file, an unreadable file or a missing key gives the default for that key. An unreadable file is moved to `settings.json.bad` first so nothing is lost. The settings are `theme` (`light`, `dark`, `system`), `textSize` (14 to 28 px, default 19), `redLetters`, `verseNumbers` and `studyMarks`. The grammar colours setting in the design is M3 and has no key yet. Writes go to a temporary file, then rename.

**IPC.** Commands are plain functions of `step-core` with serde types: `get_settings`, `set_settings`, `list_modules`, `remove_module`, `app_info` and `install_status`. The first-start installation runs on its own thread and sends `install-progress` and `install-done` events; `install_status` lets a window that opens late ask where it stands. The TypeScript types are generated from the Rust types with `ts-rs` and checked in; CI fails if the generated files are out of date. Errors cross the boundary as `{ code, message }` with a stable code, never as a Rust debug string.

**Front end.** The tokens (vellum and lamplight surfaces, olive `#4d5a1c` as brand with a saffron ledge, cinnabar for red letters, Fraunces, Source Serif 4 and Figtree, Gentium Plus for original-language text) come from the design system and become CSS variables in one file, with a light and a dark set. shadcn/ui components are copied into the repository and restyled from the tokens. Routing is a hash router, so a later web build needs no server rules. Server state (settings, modules) goes through TanStack Query and nothing else holds a copy. The **System** theme follows `prefers-color-scheme`.

**Layout.** The shell follows the UI design: a left sidebar with Read, Search, Library, Notes and bookmarks and Settings. Search and Notes are shown greyed out until M2b and M3. Under 640 px the sidebar becomes the design's bottom tab bar, and nothing in the shell scrolls sideways at 360 px wide. The floating chapter circle is part of the reading change. Help is not in the design: a Help card at the bottom of Settings opens it (proposed, wireframed). Buttons are 44 px high, except the small 36 px buttons the design allows in dense desktop lists. Visible focus rings, `aria-current` on the active screen, and no motion when the system asks for reduced motion.

**Help page.** A React page with a few sections of plain text, a table of contents and no network use, laid out like the Settings screen (cards on the design's tokens). The full guide stays on the docs site.

## Decisions

- **`ts-rs` for the IPC types.** One small crate, no Tauri dependency, types checked in. Alternative: `tauri-specta`, which would tie the generator to Tauri and leave `step-core` types outside it. Revisit if `ts-rs` cannot express a type we need.
- **Hash router, TanStack Query, no global store.** Enough for M2a; React state keeps UI-only state.
- **Settings in a file, not a database.** The notes database (SQLite, M3) is a separate concern.
- **Removed bundled modules stay removed.** A "restore included modules" action is not in this change.
- **Package manager `pnpm`, as the docs site does.** The front end is its own project in `app/`, not part of the docs workspace.

## Risks

- **Licences of the bundled modules.** Each module's About and copyright text must be read before it goes in the installer ([ADR 0009](/docs/adr/0009-ship-bsb-and-strongs-lexicons)). A module whose text forbids redistribution or commercial use does not go in. Task 4.1 does this first.
- **Installer size.** The full BSB and two lexicons are small next to Tauri's own binary, but this is measured, not assumed (task 4.3).
- **Linux build dependencies.** Tauri needs WebKitGTK and other system packages. The CI job installs them, and the cost in minutes is noted in task 5.2.
- **Tauri on a SHA-256 repository.** CI already clones with plain `git` because `actions/checkout` fails here. The new jobs do the same.
