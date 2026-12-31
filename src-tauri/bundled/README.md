# Included modules

The installer carries the modules that come with the app (the BSB, the Strong's Greek and Hebrew
lexicons and the Treasury of Scripture Knowledge, [ADR 0009](../../docs/content/docs/adr/0009-ship-bsb-and-strongs-lexicons.mdx)). Their
files are **never committed**: everything in this folder except this file and `.gitkeep` is ignored.

Build the folder from complete modules kept somewhere else (a SWORD module folder holding `mods.d` and `modules`):

```
cargo run -p step-core --example make_bundled -- <folder with the complete modules> src-tauri/bundled \
  BSB StrongsGreek:required StrongsHebrew:required TSK
```

This copies each module's files and writes `bundled.json` with a SHA-256 of each module. At first
start the app installs the modules listed there, after checking the checksums. `:required` marks a
module the app cannot work without (the lexicons): it cannot be removed.

Then build the app as usual (`tauri build`). The folder ends up in the installer as a resource.

Size, measured on Linux (`tauri build --bundles deb`, 2026-12-31): the installer is 20.98 MiB with
no modules, 29.82 MiB with the BSB and the lexicons, and 32.35 MiB with TSK too, so TSK adds about
2.5 MiB and the four modules about 11.4 MiB. TSK takes about 2.8 MB on disk in the installed app,
and as much again in the user's library after the first start.
