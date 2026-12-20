# Test fixtures

Small SWORD modules that the module-reading golden tests read when `JSWORD_RS_MODULES` is not set,
so that CI can run them. What JSword reads from them is recorded in `../golden/fixtures`.

Nothing here is a complete module, and none of it is part of the app (the modules the app ships are complete ones, listed in [THIRD-PARTY-NOTICES.md](../../../../THIRD-PARTY-NOTICES.md)).
Licences and credits are in [THIRD-PARTY-NOTICES.md](../../../../THIRD-PARTY-NOTICES.md).

| Module | What it is | Covers |
|---|---|---|
| `ASV` | a few chapters of the American Standard Version (public domain) | zText, book blocks, ZIP, OSIS with Strong's numbers, KJV numbering |
| `FxEnglish` | a few chapters of a public-domain English Bible, renamed (see the notices) | OSIS with the list markup that JSword has to repair |
| `Tisch` | a few chapters of Tischendorf's 8th edition (public domain) | Greek New Testament with Strong's numbers, morphology, lemmas and variant readings, polytonic |
| `OSHB` | a few chapters of the Open Scriptures Hebrew Bible | MT numbering, Hebrew points, morphology |
| `TSK` | a few chapters of the Treasury of Scripture Knowledge (public domain) | zCom, ThML |
| `StrongsGreek` | 14 entries | zLD, TEI, Strong's key normalisation |
| `StrongsHebrew` | 14 entries | RawLD, the entry with no key |
| `SynNRSV` | invented text | NRSV numbering, chapter blocks, a verse that is not well-formed |
| `SynMT` | invented text | MT numbering, empty New Testament files |
| `SynLzss` | invented text | LZSS (the default), verse blocks, Vulgate numbering, plain text |
| `SynWide` | invented text | zText4, Luther numbering |
| `SynRaw` | invented text | RawText in Windows-1252 |
| `SynDict` | invented text | zLD with LZSS, small blocks, a link entry |

The `Syn*` modules contain invented words, not Bible text. Real modules that may not be
redistributed (MorphGNT, SBLGNT, and any module with a non-commercial or no-derivatives licence)
are not here; the synthetic modules stand in for the formats they use.

## Rebuilding

```sh
cargo run -p jsword-rs --release --example make_fixtures -- <complete module root> crates/jsword-rs/tests/fixtures
```

The tool needs the complete `ASV`, `BSB`, `OSHB`, `Tisch`, `TSK`, `StrongsGreek` and `StrongsHebrew` modules
(it keeps only the chapters and entries listed in `examples/make_fixtures.rs`). The output is the
same every time. Then run the Java programs on the fixtures and write the goldens (see
`tools/golden/README.md`) into `tests/golden/fixtures`, and add a line to `tests/golden/CHANGES.md`.
