# Proposal

## Why

Importing from files is not enough for most users. They expect to browse available modules and download them, as STEP does through JSword's installer.

## What Changes

- Browse a remote module repository, such as a CrossWire source, and download modules with progress and cancel.
- Several repositories, which the user can add and remove.
- Uninstall modules and update them to newer versions.

Out of scope: publishing modules, user accounts, payment for modules, repositories that need login.

Milestone: M3.

## Capabilities

### New Capabilities
- `module-repositories`: listing and downloading modules from remote sources.
- `module-maintenance`: uninstalling and updating installed modules.

### Modified Capabilities

## Impact

- Network access happens in Rust only, so the web view needs no broad network permission.
- Builds on `add-module-import` for safe extraction.
- Which repositories are listed by default is an open question.
