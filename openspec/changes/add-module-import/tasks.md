# Tasks

## 1. step-core (PR A)
- [x] 1.1 Add the `zip` crate (default features off, `deflate-flate2-zlib-rs` on, pure Rust) and check `cargo deny`
- [x] 1.2 Find source roots in a folder or a zip (`mods.d` up to three levels down)
- [x] 1.3 Safe zip extraction: name checks, limits on bytes written, no symlinks, duplicate names
- [x] 1.4 Check the modules in staging, with skipped reasons (`unsupported`, `already_installed`, `conflict`)
- [x] 1.5 Move into the library with rollback, under the same lock as install and remove
- [x] 1.6 `Library::import`, `ImportReport` and the error codes, with a progress closure
- [x] 1.7 `ModuleSummary.needsKey`; regenerate the TypeScript types
- [x] 1.8 Tests: zip and folder sources, nested root, several modules, corrupt zip, `..` and absolute names, symlink, bomb limit, duplicate, rollback on failure, a key-needing module

## 2. src-tauri and app (PR B)
- [x] 2.1 Command `import_modules(kind)` on a blocking thread with `import-progress` events; it returns the report, or nothing when the user cancels
- [x] 2.2 The system dialog is opened from Rust (`tauri-plugin-dialog`), so the window names no path and the capability list gains no permission
- [x] 2.3 Library screen: two buttons (zip file, folder), progress bar, result and error banners, "Needs a key" mark
- [x] 2.4 Fake `Api` and component tests; Tauri mock-runtime tests
- [x] 2.5 Help page: importing paragraph
