# Design

## Context

`Library::import` already extracts a SWORD zip safely into a staging folder, checks it and moves it into the library with the conf file last. A SWORD repository serves the same kind of zip, one per module, plus a `mods.d.tar.gz` that holds every module's conf file. JSword's `AbstractSwordInstaller` does exactly this: fetch `<catalog>/mods.d.tar.gz`, parse the confs, fetch `<packages>/<Initials>.zip` and unpack it. So the new work is networking, the catalog, replacing a module, and the screen.

## Repositories

A repository is a name and two HTTPS folder addresses, one for the catalog and one for the packages.

| Name | Catalog folder | Package folder | Default |
| --- | --- | --- | --- |
| CrossWire | `https://crosswire.org/ftpmirror/pub/sword/raw` | `https://crosswire.org/ftpmirror/pub/sword/packages/rawzip` | on |
| eBible.org | `https://ebible.org/sword` | `https://ebible.org/sword/zip` | on |
| CrossWire Beta | `https://crosswire.org/ftpmirror/pub/sword/betaraw` | `https://crosswire.org/ftpmirror/pub/sword/betapackages/rawzip` | off |

The paths are those of JSword's `InstallManager.plugin` and STEP's `step.core.properties`, moved to HTTPS. Checked on 2026-12-26: all three catalogs answer over HTTPS (CrossWire 435 entries or so, eBible.org about 1,500, Beta a handful), and `KJV.zip` and `engweb2025eb.zip` hold `mods.d` and `modules` only.

eBible.org puts a year in many ids (`engweb2025eb`), so a new edition can arrive as a new module, not as an update of the old one. The app does not guess that two ids are one Bible.

STEP also lists a server of its own for licensed texts, which is not for us. Bible.org, Xiphos, IBT and STEP Bible are listed by CrossWire as FTP servers, so they are not offered. CrossWire's `masterRepoList.conf` is not read: a remote file should not be able to add servers to the app.

The list, what the user turned off or added, and which repository each module came from are kept in `<config>/repositories.json`, apart from `settings.json`.

## Network

- **HTTPS only**, redirects included. SWORD repositories publish no checksums or signatures, so TLS is the only proof of what arrives.
- **Only on request.** Nothing is fetched at start-up or in the background. A request happens when the user presses Refresh or "Check for updates", opens a repository that was never fetched, or presses Download or Update.
- **A notice before the first request**, shown once and enforced in the core (`notice_required`): downloading connects to the listed servers, and where Bible software is dangerous that can expose the user; importing from a file needs no network. CrossWire asks its front ends to warn like this.
- **Client:** `ureq` 3 (blocking, like the rest of `step-core`) with rustls and the system's certificate store. It sits behind a `Fetch` trait, so tests use a stand-in and never touch the network. `reqwest` was the other choice; it needs an async runtime in the core.
- **Licences:** rustls brings ISC code, which `deny.toml` does not allow yet. Adding it is part of PR A, with a line in `THIRD-PARTY-NOTICES.md` if the licence asks for one.
- **Android** needs a set-up step for the system certificate store. That is an M4 task.

## Catalog

The `mods.d.tar.gz` of each repository is kept in `<data>/repositories/<id>/` with the time it was fetched. The list opens from that copy, offline too, and shows its date. A refresh that fails leaves the old copy in place. The new copy replaces it only after it has been read in full.

It is untrusted input: at most 20 MB compressed, 100 MB unpacked and 20 000 entries. Only regular `*.conf` entries are read, in memory, with `jsword_rs::conf::Conf`; nothing from the catalog is written under its own name. A conf that cannot be parsed, or whose name is not a plain file name, is left out.

Each entry shows the description, kind, language, version, size (`InstallSize`), licence line, and one state:

- **Not installed**, **Installed** or **Update available**.
- **Cannot be used yet**, with the reason: needs a key, or a format the app cannot read (ThML, GBF, bzip2 or xz compression, an unknown versification or driver; eBible.org's `SynodalP` is let through, as its Bibles read correctly as KJV). The rule lives in one function next to `Module::open`, and changes when those formats land.

Only modules the app can put to use are listed: Bibles and lexicons. Commentaries and general books are M5. eBible.org alone has over a thousand modules, so the list has a language filter and a text filter, and starts on English.

## Download

1. The zip goes to `<data>/downloads/<id>-<n>.part`, not into the library; `<n>` keeps a cancelled download that is still ending apart from the next one. It is deleted on success, failure, cancel and at the next start.
2. The existing extraction and checks run on it, with one more rule: the zip must hold exactly the module asked for. Anything else fails with `download_mismatch`. A module whose data folder is not its own (shallower than `modules/<kind>/<driver>/<name>`, or overlapping another module's) is refused, on import too; removing or updating never deletes another module's files.
3. The install takes the library lock only now, so removing and importing stay possible during a long download. The checks are repeated under the lock.

One download runs at a time, and other Download buttons wait. The call returns when the download ends; `download-progress` events carry the module, the bytes received and the total when the server says it. A download is at most 2 GiB, counted on bytes received.

**Cancel** sets a flag that is checked between reads. A blocking read on a dead connection cannot be interrupted, so the call returns at once and the abandoned reader deletes its own file when its time limit ends.

## Updates

- A module's version is its conf `Version`, `1.0` when there is none, compared number by number between the dots. A lower version is never offered.
- JSword compares the server file's last-modified time with the local file's. That is not copied: an imported or bundled module has a meaningless local time.
- An update comes from the repository the module was downloaded from. For an imported or included module it comes from the first enabled repository that has the same id, CrossWire first. Two repositories can use one id for different texts, so the dialog names the repository.
- Included and required modules can be updated. Required only forbids removal.

**Replacing safely.** Import today never replaces a file, and a crash between deleting the old module and moving the new one would leave neither. So a replace:

1. Writes `<library>/.backup/<id>/journal.json` with the old and new file lists.
2. Moves the old files into that folder, conf first, then moves the new files in, conf last.
3. Marks the journal done and deletes the folder.

The journal also says whether new files have started to arrive, so that undoing never deletes an old file that shares its name with a new one.

`Library` undoes an open journal (or tidies up a done one) when it is opened. The backup is **not** under `.staging`, which import and bundled installation delete.

`Change::Removing` is sent before the old files move, so a running index build stops; `Change::Done` then makes search rebuild the index, as it already does for changed files. A chapter read during the swap may fail once and is asked again when the library changes.

## Interface between core and UI

New types in `step-core`: `Repository`, `Catalog`, `CatalogEntry`, `CatalogState`, `DownloadProgress`. `ModuleSummary` does not change: the screen joins updates to installed rows by id, and a catalog entry with an update carries `installed_version`.

Commands: `list_repositories`, `accept_network_notice`, `add_repository`, `set_repository_enabled`, `remove_repository`, `get_catalog(repository, refresh)`, `get_saved_catalog(repository)` (never sends a request; the screen opens with it), `download_module(repository, id)` (installs or updates), `cancel_download`, and event `download-progress`.

New error codes: `repository_unreachable`, `bad_catalog`, `download_failed`, `download_mismatch`, `download_cancelled`, `busy`, `invalid_repository`, `notice_required`.

## Screen

The mockup's Library screen has the parts needed: "Available to download" with kind tabs, a progress bar with Cancel, an Installed chip, "Check for updates", and a Repositories card with "Add repository".

**The mockup has nothing for these**, so they follow the existing design system and need the owner's eye: the language and text filters, size, licence and catalog date; an "Update" button on an installed row; "Cannot be used yet"; the first-use notice; the "Add repository" form; offline, unreachable, loading and empty states; removing or turning off a repository. The "Commentaries" tab is left out, and on the phone the mockup's "Available" tab is M4 layout work.

## Shared files

Other M3 plans run at the same time (display switches with grammar colouring, and search). This change mostly adds new files: `step-core/src/repository/`, `app/src/ipc/fakeRepositories.ts`, `app/src/screens/library/`. It edits these shared ones, by adding only:

| File | What is added |
| --- | --- |
| `crates/step-core/src/error.rs` | error codes, at the end of `ErrorCode` |
| `crates/step-core/src/lib.rs` | module, `StepCore` field, `export_types` lines |
| `src-tauri/src/lib.rs`, `tests.rs` | commands, `Host` method, handler list |
| `app/src/ipc/api.ts`, `tauri.ts`, `types.ts`, `generated/` | methods and types |
| `app/src/ipc/fake.ts` | only spreads the methods of `fakeRepositories.ts` |
| `app/src/hooks/queries.ts`, `screens/Library.tsx`, `screens/Help.tsx` | hooks, the new sections, help text |
| `Cargo.lock`, `deny.toml` | dependencies |

**Overlap with the search plan (`add-search-improvements`).** It also edits `library.rs` (removing a module forgets its stemming switch), `src-tauri/src/lib.rs` and `app/src/ipc/`. **An update is not a removal:** the switch, and any later per-module setting, must survive it. So the forgetting belongs in `Library::remove` itself, not in a listener for `Change::Removing`, which a replace also sends to stop the index build. Whichever of the two lands second adds a test that updating a Bible keeps its switch.

`settings.rs` and `view.rs` are not touched. `library.rs` and `import.rs` are, for the replace step. PRs A and B barely overlap the other plans. PR C should merge `main` after whichever other front-end work lands first, and regenerate `generated/`.

## Risks

- **CrossWire's HTTPS is recent** (announced December 2023). If a default stops answering over HTTPS, it is not fetched over HTTP instead.
- **A hostile or broken repository** can offer a damaged or huge file. Limits, the mismatch rule and the existing safe extraction cover this; a changed text with a valid shape cannot be detected.
- **A user-added repository** is trusted as far as its modules. The form says so.

## Decided by the owner (2026-12-26)

1. CrossWire and eBible.org are on by default; CrossWire Beta is off.
2. Only Bibles and lexicons are listed. Commentaries stay hidden until the app can open them.
3. The notice before the first network request is shown, once.
