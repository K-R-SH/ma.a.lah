# Design

## Approach

**Where the code lives.** The import is a method of `Library` in `step-core` (L2). It does file work and policy, and `jsword-rs` only reads modules, so nothing is added to `jsword-rs`. `src-tauri` adds the file picker, a command and progress events (PR B). `step-core` still has no Tauri in it. The new dependency is the `zip` crate (MIT) with only its pure-Rust deflate feature (`deflate-flate2-zlib-rs`).

**What a source looks like.** A SWORD module tree: a folder `mods.d` with `*.conf` files and a folder `modules` with the data. A zip file or a chosen folder may hold that tree at its top or inside a folder (`BSB/mods.d/...`, which is how most zips are made). The importer looks for `mods.d` folders at most three levels down and takes the shallowest ones. Nothing found means the error `no_modules`.

**Steps.** For every source root found:

1. **Read.** For a zip, only the entries under `<root>/mods.d/` and `<root>/modules/` are extracted, into a staging folder inside the library (`.staging/import-<n>`), with the prefix removed. For a folder, nothing is copied yet.
2. **Check.** The confs are read with `discover`. For every module the data files are listed with the same `module_files` that install and remove use, and the module is accepted only if its data files exist. A module that `jsword-rs` does not support is listed as skipped with the reason `unsupported`. A module already in the library is skipped with the reason `already_installed` (updating is `add-module-repositories`). A module whose files would replace a file that is already in the library is skipped with the reason `conflict`.
3. **Move.** The accepted modules are copied or moved into the library, data files first and the conf file last, as bundled installation does. If any step fails, every file written by this import is removed again and the library is as it was.

The staging folder is always removed at the end, and also at the start of the next import or installation, so a crash leaves nothing behind that matters. Import and installation take the same lock as removal, so only one of them changes the library at a time.

**Safe extraction.** Every zip entry name is checked before anything is written. It is rejected, and with it the whole import, when it is absolute, has a drive prefix, contains `..`, a backslash, a NUL or an empty part, or is a symbolic link. Names are taken as stored: nothing is "fixed up". Limits stop zip bombs. They count bytes really written, not the sizes the archive claims: at most 100 000 entries, at most 4 GiB in all and at most 2 GiB for one file. A folder source is read the same way: symbolic links are not followed or copied, and files that are not regular files are ignored.

**Restricted modules.** A module with a `CipherKey` line is imported like any other. `ModuleSummary` gets `needsKey`, true when the key is declared and empty (`ModuleInfo::needs_key`). The licence line is already shown. Entering a key is `add-module-ciphers`.

**Result and errors.** A successful import returns `ImportReport { imported: [id], skipped: [{ id, reason }] }`. The call fails, and changes nothing, with one of `no_modules`, `bad_archive` (not a zip, corrupt, entry unreadable), `unsafe_path`, `too_large` or `io`. When every module was skipped the call succeeds with an empty `imported` list, and the UI says why. The messages are written for people and name the file or entry that caused the problem.

**Choosing the source.** The window does not send a path. The command takes only the kind (`zip` or `folder`), and Rust opens the system dialog (`tauri-plugin-dialog`, used from Rust only) and imports what was chosen. A compromised web view therefore cannot point the import at an arbitrary place, and the window needs no dialog or file permission. Dragging a file onto the window is not in this change: the paths a drop delivers would have to be handled in Rust too.

**Progress.** The import calls a `progress` closure with the stage (`reading`, `checking`, `installing`), the number of the item done and the total, like the bundled installation. The command turns it into an `import-progress` event and runs the call on a blocking thread so the UI stays responsive. The call returns when the import ends, so there is no separate done event.

## Decisions

- **Skip, do not replace, a module that is already installed.** Replacing would silently change what a user has, and updates have their own change. The skip is shown, so nothing is lost without notice.
- **Extract only `mods.d` and `modules`.** Zips from CrossWire sites carry other files (`README`, `.git`) that have no business in the library.
- **Whole import fails on an unsafe path.** One bad entry means the archive cannot be trusted, so nothing is imported from it.
- **No `zip` features beyond deflate.** Encrypted, bzip2, zstd and AES entries are rejected as `bad_archive` with a message. Bzip2/XZ inside modules is a separate change (`add-bzip2-xz-blocks`).
- **Code in `step-core`, not `jsword-rs`.** `jsword-rs` is LGPL and mirrors JSword; the import is app policy and stays MIT-0.

## Risks

- **Large archives need disk twice** (staging, then library). Moving, not copying, from staging keeps the second step cheap on one disk. Checking free space is not done now.
- **Windows reserved names** (`CON`, `NUL`, trailing dots) in an archive. The module layout is lower-case ASCII in practice, so these are rejected as `unsafe_path` too.
- **Case-insensitive file systems** can make two entries land on one file. Duplicate entry names after lower-casing are rejected.
