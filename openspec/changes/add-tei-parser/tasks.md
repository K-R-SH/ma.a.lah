# Tasks

This is PR A of M2b. It touches `jsword-rs` only. It waits for the plan's review, and `add-word-study` starts after it merges.

## 1. jsword-rs
- [x] 1.1 Typed nodes `Entry`, `Orth`, `Pron`, `Def` in `osis::Node` (serde, serialisation back to text, `unknown` kept for every other TEI element)
- [x] 1.2 A closing tag with no opening tag is dropped and counted as a warning (the parser's existing repair rule)
- [x] 1.3 `Module::read_entry_doc(key)` for TEI, and for plain-text lexicons (text nodes with `Lb` between lines), chosen by `SourceType` in the conf
- [x] 1.4 Extend `tools/golden/OsisDump.java` to dictionary modules; record the StrongsGreek and StrongsHebrew fixture entries into `tests/golden/fixtures`; note it in `tests/golden/CHANGES.md`
- [x] 1.5 Golden test: for every fixture entry of both lexicons, the Rust tree equals JSword's structure and text (plain text), or JSword's text without space, tab and newline (TEI: JSword's filter drops the TEI elements and pads each with a space, so there is no structure to compare)
- [x] 1.6 Unit tests: entry with all five elements, `orth` kinds, an unmodelled TEI element kept as unknown with its attributes, the stray closing tag, a plain-text entry with two paragraphs, `<` in plain text, an empty entry, entry 00000
- [x] 1.7 Coverage stays at or above the crate's floor; `cargo clippy`, `cargo deny` unchanged
