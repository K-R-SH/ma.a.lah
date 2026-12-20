# step-core

The app's core: the module library and the settings store. No UI, no Tauri (ADR 0001).

- `settings`: `settings.json`, defaults for anything missing, atomic writes, an unreadable file kept as `settings.json.bad`.
- `library`: lists the installed modules (through `jsword-rs`), installs the modules that come with the app, removes modules under the rules (the Strong's lexicons are required; the last Bible stays).
- `bundled`: `bundled.json` and the checksum of a module's files.

The TypeScript for the types that cross to the UI is generated into `app/src/ipc/generated`:

```
UPDATE_TS=1 cargo test -p step-core --test types
```

A plain `cargo test` fails when those files are out of date.
