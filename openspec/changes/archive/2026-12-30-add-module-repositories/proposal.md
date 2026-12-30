# Proposal

## Why

Importing from files is not enough for most users. They expect to browse available modules and download them, as STEP does through JSword's installer.

## What Changes

- Browse a remote module repository and download modules, with progress and cancel.
- Several repositories, which the user can add, turn off and remove. CrossWire and eBible.org come with the app.
- Update an installed module to a newer version.
- The app uses the network only when the user asks for it.

Removing a module is already built (`add-module-import` and the `module-library` spec), and search indexes already follow removals. This change adds no new removal rules.

Out of scope: FTP and plain HTTP repositories, publishing modules, user accounts, payment, repositories that need a login, entering cipher keys (`add-module-ciphers`), reading new module formats (`add-thml-parser`, `add-gbf-parser`), background or automatic updates.

Milestone: M3.

## Capabilities

### New Capabilities
- `module-repositories`: listing and downloading modules from remote sources.
- `module-maintenance`: updating installed modules.

### Modified Capabilities

## Impact

- Network access happens in Rust only. The web view gets no new permission and the content security policy does not change.
- New dependencies in `step-core`: an HTTPS client and a tar reader. `deny.toml` must allow one or two more licences.
- Builds on `add-module-import` for safe extraction.
