# Design

Read in `STEPBible/jsword` (branch `jsword-stepbible-2026Q1`): `book/filter/thml/`.

- **One tree.** A `thml` parser beside `osis.rs` reuses the XML reader and the `Node` types. Elements with an OSIS equivalent map as JSword maps them (`scripRef` to `Reference`, `note`, `b`, `i`, `br`, `p`, `div`, headings, lists, tables). Anything else stays as `Unknown` with its children, so nothing is lost.
- **TSK uses** `scripRef`, `br` and `sync`. `sync type="Strongs"` marks the word before it, as in `SyncTag`.
- **Stray markup.** TSK has pieces such as `<See definition 1497|,>` that are not tags. They are kept as text with a warning. JSword falls back to removing all tags for the whole entry, which would lose the references; that is not copied.
- **Named entities.** HTML's (`&uuml;`, `&nbsp;`) become their characters, as in `XMLUtil.cleanAllEntities`, with the punctuation that class lacks added. An unknown one stays text; JSword puts a space there.
- **References.** A `passage` attribute wins; otherwise the element's text is parsed with the entry's verse as context (`ScripRefTag`): `15` is a verse of this chapter, `8:22` a chapter of this book. `reference.rs` gets a parse function that takes that starting context. The result is an `osisRef`. What cannot be parsed keeps its text and gets no target.
- **Encoding.** TSK has a few invalid bytes; they are replaced, as for other modules.

## Parity

A golden test records, for chosen TSK verses, the `osisRef` list JSword produces, plus the text. A run over every TSK entry outside CI counts the references that differ; the differences left are listed in the test notes. The fixtures already hold a trimmed TSK.
