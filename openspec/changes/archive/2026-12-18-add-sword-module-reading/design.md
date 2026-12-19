# Design

## Approach

- One crate, `jsword-rs`, with no Tauri or UI dependency (ADR 0001). All file access goes through the `Storage` trait (`read`, `read_range`, `len`, `list`, `exists`). `FsStorage` reads a folder and `MemStorage` holds files in memory, so a browser build can supply its own.
- The configuration parser follows JSword's `SwordBookMetaData` and `ConfigEntryType`, not the SWORD conf format on paper: keys are case-sensitive, only some keys continue over lines, values from a fixed list are normalised and unknown ones dropped, the first value wins for a repeated key, and a missing versification means KJV. The golden test compares all 209 properties of 11 modules byte for byte.
- Module text is decoded as Windows-1252 unless the module says UTF-8, because JSword's default `Encoding` is Latin-1. Control bytes and `0x81 0x8D 0x8F 0x90 0x9D` become spaces, as in `clean1252`.
- `zText` and `RawText` share one verse-index reader. The NT index keeps JSword's leading dummy record. `RawLD` and `zLD` use a binary search over upper-cased keys, Strong's key normalisation and `@LINK` entries. A one-block cache keeps sequential reads fast.
- A damaged file gives `Error::Data` naming the module and the file. A module with a cipher key gives `Error::KeyNeeded`; supplying a key gives `Error::Unsupported`.

## Decisions

- **Not done on purpose:** deciphering (the spec asks for reporting only), BZIP2 and XZ block compression (`Error::Unsupported`; no test module uses them), general book and devotion modules.
- **Golden data** holds counts, hashes and sampled results, never module text. The raw Java dump stays outside the repository (see `tools/golden/README.md`).

## Risks

- The golden suite runs on 10 modules. Other modules may exercise paths these do not (cipher, LZSS blocks, `zText4`). LZSS and `zText4` have unit tests only.
