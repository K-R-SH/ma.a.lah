# ma.a.lah

[![AI-DECLARATION: copilot](https://img.shields.io/badge/䷼%20AI--DECLARATION-copilot-fee2e2?labelColor=fee2e2)](https://ai-declaration.md)

A planned rewrite of [STEP](https://github.com/STEPBible/step) as a Tauri + React (shadcn/ui) desktop app, on top of a Rust port of [JSword](https://github.com/STEPBible/jsword).

Status: milestone M2 is built: reading, navigation, the parallel view, word study and search on desktop. `crates/jsword-rs` reads SWORD modules, `crates/step-core` holds the module library, settings, word study and search, `src-tauri` is the Tauri 2 shell and `app` is the React front end. M3 (desktop parity) comes next. The docs live in `docs/` (Fumadocs).

Docs:

```
cd docs
pnpm install
pnpm dev     # http://localhost:3000
```

The app (Rust, Node 22 and pnpm 10; on Linux also the packages Tauri needs, see `.github/workflows/app.yml`):

```
cargo test -p step-core -p maalah        # core and the commands the UI calls
cd app && pnpm install
pnpm dev                                   # the UI alone in a browser, with a fake back end
pnpm lint && pnpm types && pnpm test       # Biome, tsc, Vitest
cd ../src-tauri && ../app/node_modules/.bin/tauri dev    # the real window
```

The BSB and the Strong's lexicons are built into the installer from complete copies kept outside the repository: see [src-tauri/bundled/README.md](src-tauri/bundled/README.md). Without them the app starts with an empty library.

How much AI was involved is stated in [AI-DECLARATION.md](AI-DECLARATION.md).

## Licence

MIT-0 for the repository, except `crates/jsword-rs`, which is a port of JSword and stays LGPL-2.1-or-later. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
