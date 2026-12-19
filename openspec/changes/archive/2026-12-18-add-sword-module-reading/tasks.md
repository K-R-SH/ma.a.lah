# Tasks

## 1. Crate and storage
- [x] 1.1 Workspace and `jsword-rs` crate, licence notices
- [x] 1.2 `Storage` trait, `FsStorage`, `MemStorage`

## 2. Configuration and discovery
- [x] 2.1 Conf parser with JSword's key rules
- [x] 2.2 Module discovery and the supported-driver filter
- [x] 2.3 Golden test: 11 modules, 209 properties identical to Java

## 3. Readers
- [x] 3.1 Block compression: zlib, LZSS (BZIP2 and XZ report unsupported)
- [x] 3.2 zText, RawText (including zText4), commentaries
- [x] 3.3 RawLD and zLD dictionaries
- [x] 3.4 Cipher-locked modules reported, damaged files named in errors

## 4. Checks
- [x] 4.1 Golden test: about 235,000 entries of 10 modules, roll-up hashes identical to Java
- [x] 4.2 Scenario tests for each spec scenario on synthetic in-memory modules

Moved out of this change: golden run in CI to `add-golden-tests-in-ci`; cipher keys to `add-module-ciphers`; BZIP2 and XZ blocks to `add-bzip2-xz-blocks`.
