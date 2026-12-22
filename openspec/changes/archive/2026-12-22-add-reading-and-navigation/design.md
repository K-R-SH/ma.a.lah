# Design

## Approach

**Where the code lives.** Reading is a set of methods on `Library` in `step-core` (L2, no Tauri), in a new `reading` module. `jsword-rs` already offers everything it needs: `module::discover`, `sword::Module` (`read_ordinal_doc`), `Versification`, `VerseKey::parse`, `books`, and `mapping::map_verse`. `src-tauri` only adds commands. The React app renders what comes back. Nothing from this change goes into `jsword-rs`.

```mermaid
flowchart LR
  UI["Reader / Parallel / Navigate"] -->|"get_chapter, get_parallel,<br/>list_books, resolve_reference"| T["src-tauri commands"]
  T --> C["step-core: Library + reading"]
  C --> J["jsword-rs: Module, Versification,<br/>VerseKey, map_verse"]
  C -->|"view tree (JSON)"| UI
```

**Open modules are cached.** `Library` keeps `Arc<Module>` handles in a map keyed by module id, so a chapter request does not parse the conf and open the files again. `Module::open` reads no verse text, and `Module` keeps one decompressed block at a time, so memory stays small however large the module is. The map is cleared for a module when it is removed, imported over, or installed (the code that already takes the `changing` lock does this).

**Commands.** All are read-only and take ids and places, never paths.

| Command | Returns | Notes |
|---|---|---|
| `list_books(module)` | `BookInfo[]`: OSIS id, name, short name, chapter count, testament, `hasText` | In the module's versification order. `hasText` is false for a book the module has no text for (an NT-only module has empty Old Testament files). |
| `get_chapter(module, book, chapter)` | `Chapter` | See below. |
| `get_parallel(modules, book, chapter)` | `ParallelChapter` | See below. |
| `resolve_reference(module, text)` | `Place` | Parses under the module's versification. Fails with `invalid_reference`. |
| `convert_place(from, to, place)` | `Place` | Maps a place when the user changes the version. Fails with `no_such_book` when the other version lacks the book. |
| `get_reading_state`, `set_reading_state` | `ReadingState` | Last place and versions. |

`Place` is `{ book, chapter, verse? }` with the book as an OSIS id (`John`). Only a place in the versification of the module it was asked about is meaningful, so every command names the module.

**What a chapter is.** There is no chapter call in `jsword-rs`, so `get_chapter` reads the verses in order, from `ordinal(book, chapter, 0)` (the chapter heading) to `ordinal(book, chapter, last_verse)`, with `read_ordinal_doc`. Chapter 0 is the book introduction, and it is shown on top of chapter 1 of that book. Verses that come back empty are kept (a module may skip verses), and a chapter in which every verse is empty is reported as `empty: true` so the UI can say "this version has no text for John 3".

```
Chapter {
  module, book, chapter, title            // "John 3" in the app's language
  previous: Place | null, next: Place | null   // across books; null at Genesis 1 and Revelation 22
  direction: "ltr" | "rtl", language      // from the module's conf, for Hebrew and Arabic
  blocks: Block[]                         // the view tree
  empty: boolean
  warnings: number                        // verses that needed repair (not shown, logged)
}
```

**The view tree.** The OSIS document tree from `jsword-rs` is verse-sized, and OSIS paragraphs and poetry often start in one verse and end in another (milestones `sID`/`eID`, unclosed `<lg>`). So the chapter is not just a list of verse trees. `step-core` flattens the verse documents into one ordered stream of events (open, close, leaf), closes whatever a verse leaves open at the end of the chapter, and builds **blocks**: heading, paragraph, line group (with lines and their indentation), and the like. Inside a block there are inline nodes: text, verse number, word (Strong's numbers, lemma and morph kept as data), quote with speaker (words of Jesus), divine name, emphasis, translation-change (italic), note marker, and unknown (kept, shown as its text). Notes are numbered per chapter, and their text is carried on the marker node. This is the "step-core adds view-specific data" step of the [rendering page](/docs/architecture/rendering).

The view tree is a type of its own in `step-core` with `ts-rs` types, converted from `osis::Node`. The alternative, deriving `ts-rs` on the `osis` types, would put UI concerns into the LGPL crate and could not carry note numbers or block structure.

**Rendering.** React renders one component per node type. Options are props, not a second pass: red letters, verse numbers, text size and Study marks come from the existing settings. With Study marks on, a word with Strong's data gets the 2px line below it (`StrongsWord` in the design system). In M2a a word is not interactive: `Word` carries its data attributes so word study (M2b) can add the handler without touching the tree. Note markers toggle the note inline, under the verse (a button with `aria-expanded`), which needs no new component. A cross-reference inside a note is shown as text.

The chapter is rendered whole, not virtualised. The longest chapter (Psalm 119, 176 verses, about 2,400 English words) is a few thousand DOM nodes with Study marks on, because each Strong's word is its own element, and four Parallel panes can reach 10,000 to 20,000. Desktop browsers and React handle that without trouble. Virtualising would break find-in-page, scrolling to a verse, selection across a long stretch and level rows in Parallel. The render time of Psalm 119 in four panes with Study marks on is measured in PR B and PR C against a stated limit (tasks 2.7 and 3.4). If a slow device misses it (a phone, which is M4), the first remedy is to render only the verses near the view. The [rendering page](/docs/architecture/rendering) says long chapters use virtualisation; it is changed to say "whole books, if ever shown, and slow devices that miss the limit use it".

**Text direction and language.** The Reader sets `lang` and `dir` from the module (`Lang`, and the direction in the conf). A Hebrew chapter is right to left, and in Parallel each pane has its own direction.

**Navigation.**
- The place lives in the URL (the hash router already exists): `#/read/<module>/<book>/<chapter>?v=16`. Reload and the browser's own back keep working in `pnpm dev`, and the shell needs no router state of its own.
- `resolve_reference` uses `VerseKey::parse`, so every book name and abbreviation of `jsword-rs` works, and so does `Jn3.16`. A chapter alone (`John 3`) opens the chapter without a verse. A book alone opens chapter 1. A range (`John 3:16-18`) opens the chapter at the first verse and marks the whole range (see Questions settled in review). Anything else gives `invalid_reference` with a message that names what was typed and what the version has (`John has 21 chapters`), and the current place stays.
- The Navigate dialog has the reference field and three pickers (book with an Old and New Testament switch, chapter, verse). Books come from `list_books` for the open version, so the pickers cannot offer a place that does not exist. Verse numbers come from `Versification::last_verse`.
- A `?v=` verse is scrolled into view and highlighted for a short time. With reduced motion the highlight stays without animation.
- Previous and next chapter: buttons at the top and bottom of the chapter, and `Alt+←` / `Alt+→`. Next at the last chapter of a book goes to chapter 1 of the next book of the same versification.
- Changing the version calls `convert_place`. When the book does not exist in the new version, the version does not change and a message says so.

**Parallel.** `get_parallel(modules, book, chapter)`:

1. The first module is the base. Its chapter gives the rows.
2. For every other module, each base verse is mapped with `map_verse(key, target_versification)`. The result is a passage in the other module's numbering: empty (no counterpart), one verse, or several (the other version splits or merges).
3. Each row is `{ label, cells[] }`. A cell holds the verse numbers it stands for and their blocks, or nothing. A cell that already appeared in the row above (the other version merges two base verses) is shown once, spanning both rows.
4. Verses that the other version has and the base lacks are added as extra rows (with no verse number) before the next base verse, and never inside a cell that spans rows, so no text is dropped. A verse that belongs to another base chapter (Malachi 3:19-24 in the Hebrew numbering is Malachi 4 in the KJV) is left to that chapter. The book introduction is not shown in Parallel.

Rows are aligned in one scroll area, so the panes scroll together and a verse is always level with its counterparts. The splitter is our own, from the design system's `ml-split` handle (shadcn Resizable would add a library for two behaviours): panes can be dragged and moved with the keyboard (arrow keys, Home and End on the handle, a focusable `separator`), and each pane has a minimum width of 280 px. The number of versions allowed is therefore the number that fit: up to four on a desktop window, one pane per 280 px, and "Add version" is disabled with the reason when nothing more fits. The first version can be changed (the place goes through the mapping), and any can be removed; with one left the screen is the Reader. A window that fits fewer panes than were asked for draws the first ones and says so. The versions are in the address (`?with=KJV,WEB`), and `reading.json` keeps them.

**Remembered state.** `reading.json` in the data folder (same atomic write as `settings.json`) holds the last place, the chosen versions and whether Parallel is on. First start: the default Bible (BSB) at John 1. A saved version that was removed is dropped, and the first installed Bible takes its place.

**Errors.** New codes: `invalid_reference`, `no_such_book` (the version lacks the book), `unreadable_module` (a Bible whose format `jsword-rs` cannot parse), `needs_key`. They carry messages written for people. A module that `discover` lists but cannot be read gives `unreadable_module` with its id and the reason, not an empty page.

**Performance.** Target: a chapter within 100 ms once the module is open. Reading about 30 verses from one or two blocks is cheap, and the view build is linear. A test reads Psalm 119 from a fixture module through `get_chapter` and fails above a generous bound (so a slow CI machine does not make it flaky). The real figure is measured in release mode on the full BSB and written in the PR. A module is never loaded whole: the test checks that one chapter touches a bounded number of blocks.

## Decisions

- **Whole-chapter view tree in `step-core`, not per-verse trees in the UI.** Poetry and paragraphs cross verse boundaries, and note numbering is per chapter. Doing it in Rust keeps it testable without a browser, as the rendering page already says.
- **Own view types, not `ts-rs` on `osis::Node`.** Keeps `jsword-rs` free of UI concerns and lets the view add block structure.
- **Place in the URL; remembered place in Rust.** The URL is the single source of truth while the app runs, and `reading.json` survives restarts and keeps all stored data in one folder.
- **Alignment by `map_verse`, one base version.** The first version decides the rows. The mapping code is the M1 port of JSword's and has its own golden tests, so Parallel adds no new numbering rules.
- **Panes limited by width, not by a fixed number.** Four on desktop falls out of a 280 px minimum; narrow windows get fewer. A phone reads one version until the phone layout of M4.
- **Notes open inline.** No popover component exists in the design system, and an inline note works with a keyboard and a screen reader.
- **Unsupported modules are visible.** A Bible that cannot be read says so, instead of an empty page.

## Questions settled in review

The owner accepted the proposed answer to each question (2026-12-21).

1. **Chapter circle and phone layouts.** Left for M4, as in the design docs. M2a ships Previous and Next buttons that work at every width.
2. **Structure follows the module.** Poetry lines, paragraphs and headings are shown where the module marks them, and text flows where it does not (one module may mark the lines of a psalm and another not). The check is the rendering-rules table, the Java-recorded document trees that M1 already compares against, and screenshots of STEP run locally, all on a test passage set per module.
3. **Word tap before M2b.** A tapped word does nothing in M2a; it only shows the Study line.
4. **Verse ranges.** `John 3:16-18` opens at verse 16 and marks all three verses.
5. **Notes.** One marker style for footnotes and cross-references, opened inline.
6. **Parallel on a narrow window.** Fewer panes fit, down to one, which is then just the Reader. The design's phone layout (version toggle, "Both") is M4, and the owner chose (2026-12-21) to leave how to start Parallel on a phone to M4 as well: under 640 px the app reads one version and keeps the remembered Parallel choice.

## Risks

- **Paragraph and poetry milestones across verses** are the hardest part. Mitigation: the builder is developed against the recorded Java trees and the chapters in the fixtures (Psalms, Gospels), and unknown structure degrades to plain paragraphs, never to lost text.
- **`map_verse` result shapes** (split and merged verses, extra verses) can produce odd rows. Mitigation: tests with `ASV` (KJV numbering) against `OSHB` (MT) and the synthetic `SynNRSV`, `SynMT` and `SynLzss` (Vulgate) modules; the exact chapters are chosen from what the fixtures hold.
- **Unusual modules** (no text for a book, ThML or GBF source, a key needed). These give messages, not blank pages, and are tested with the synthetic fixtures.
- **Render time of a long chapter** with many words and several panes. Mitigation: measured against a limit (see Rendering); a fallback of rendering only the verses near the view is known.
- **Old Testament Hebrew with points and cantillation** renders differently across fonts. The design already specifies Noto Serif Hebrew; the check is a visual one.
- **100 ms is a target, not a guarantee** on a slow disk with a cold block. The PR reports the measured figure.
