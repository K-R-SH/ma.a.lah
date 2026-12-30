# Design

## What STEP does, and what we take

Read in `STEPBible/step` and `STEPBible/jsword` (branch `jsword-stepbible-2026Q1`).

| STEP | Here |
|---|---|
| No user notes: `NotesController` returns sample data | Real notes, stored on the device |
| No highlights | Verse highlights |
| "Bookmarks" is the history of passages, some pinned | Recent places, and bookmarks for the pinned ones |
| Shows a module's notes and cross-reference notes, with popups on references | Notes are shown already; their references become usable |
| No TSK panel | A TSK panel, from the draft of this change and the design board |
| Three passage tables, each on its own page | The rows for the verse, in the same panel |
| Related verses by shared Strong's numbers, and subjects | Not here (word study and search changes) |

Of the Bibles checked, none marks `crossReference` notes; the BSB has about 4,700 references inside notes and the ASV 16, the KJV none. TSK holds about 85,000 `scripRef` elements, so it is what gives most verses cross-references.

## Where user data lives

SQLite through `rusqlite` with the bundled library, in `<data>/user.db`, owned by a new `step-core` module `userdata`. A database rather than a JSON file like the settings: a write must not put every note at risk, and the schema can change by numbered migrations. The library builds on the mobile targets; a web build would need its own store behind the same functions. Check its minimum Rust version and `cargo deny` first.

```
item      id (random), kind (note|bookmark|highlight), module, v11n, book, chapter, verse, end_verse,
          kjva_start, kjva_end, text, search_text, colour, created, updated
note_ref  item_id, position, v11n, osis
recent    v11n, book, chapter, visited      at most 50
```

`search_text` is the text folded by the search tokenizer's rule, so a search ignores case and accents.

## Anchors

An item keeps the key it was made on, in that Bible's numbering, and also the KJVA ordinals it maps to. A chapter is looked up by mapping its verses to KJVA, then each hit is placed with `mapping::map_verse` from the original key to the open Bible. The original key is never rewritten, so a lossy mapping does not drift. A psalm title that maps to verse 0 counts as verse 1, as in the search plan. `module` is only used to quote the verse on the Notes screen; if it is gone, the version being read is quoted.

## In the text

Marks come from their own call, `chapter_marks(module, book, chapter)`, not from `get_chapter`: saving a note does not reload the text, and `view.rs` does not change. `ChapterView` already knows which verse each piece of text belongs to. It gives a highlighted verse a background (under the selected and related word fills) and puts a small bookmark or note sign beside the verse number.

The verse number becomes a button that opens a menu: Bookmark, Highlight, Add note, Cross-references. Numbers are one tab stop per version, moved with the arrow keys, like the words. With verse numbers hidden there is no menu; the Notes screen's "+" still works. The menu is one shared `VerseMenu` component for Reader and Parallel. The word study plan adds "Words in this verse" and "Related verses" to it, so it takes a list of items, and whichever change lands first creates it.

Words in the word panel get "Add note" for the verse tapped, as on the board.

## Notes screen

As the boards `Notes` and `Notes-Phone`: list with kind filters and search, "+" (asks for a reference), and the detail with the quoted verse, the text, the user's references, Save and Delete. Tags on the board are left out. Text is plain. Export and import are in the screen's menu; the system dialog is opened by Rust, as for module import. The file is JSON with a version number; items are matched by id and the newer `updated` wins.

## Recent places

Recorded when the Reader or Parallel stays on a chapter, shown as the "Recent" chips of the `Navigate` board.

## Cross-references

- **ThML.** TSK is ThML, so `add-thml-parser` comes first.
- **Command.** `cross_references(module, book, chapter, verse)` maps the verse to TSK's numbering, reads the entry and returns it as the same inline tree notes use, with each reference resolved to places in the open Bible. The rows from the passage tables come in the same answer. `passage_text(module, places)` gives the preview, at most 10 verses a reference.
- **Passage tables.** STEP's `ot_in_nt_refs.json`, `ot_parallel.json` and `gospel_harmony.json` (`step-web/src/main/webapp/html/json`, BSD-3). A script turns them into one data file in `step-core`, and the notice goes in `THIRD-PARTY-NOTICES.md`. The quotation column of the first table is left out: it reads like ESV text. The references are written several ways (ranges, lists, "ff", another book in a Gospel column), so the script reads them all and fails on one it cannot. They are taken as KJV numbering and mapped to the open Bible. A passage in a book the open numbering does not have, such as Matthew for a Hebrew Bible, stays in KJV numbering, and its preview comes from another installed Bible. A verse is looked up on either side, so an Old Testament verse shows where the New Testament uses it. The panel lists these rows first, under "Old Testament used here", "Used in the New Testament", "Old Testament parallels" and "Gospel harmony", then the TSK entry. They need no module.
- **Panel.** It uses the word panel's dock; opening one closes the other. The entry is shown as written (TSK's phrases and remarks, then their references), so nothing is guessed about its structure.
- **Preview.** Choosing a reference, in the panel or in a note, opens the verse in an Ark UI `FloatingPanel`, as STEP does: it stays until closed, is dragged by its title bar, and several can be open. It is resized from its corner and edges and can be minimised to its title bar and restored; there is no maximise button. Resizing also works from the keyboard. On a phone it floats too, at the width of the screen less a margin. STEP's button opens the passage in a new column; ours opens it in the Reader, since Parallel shows one passage in several versions. Each panel also moves with the arrow keys and closes with Escape. A long range is cut with "Open passage" to read the rest.
- **In notes.** `ChapterView` draws a `reference` with a resolvable target as a button. A reference outside a note stays text.
- **Delivery.** TSK joins `bundled.json` as an optional module (about 2.9 MB; `DistributionLicense=Public Domain`; its conf is read again before it ships, as ADR 0009 requires). It can be removed like any module, and the downloads change can fetch it again from CrossWire.

## Commands

```
chapter_marks(module, book, chapter)   -> [{ verse, bookmark?, highlight?, notes }]
list_items(filter)                     -> [Item]
get_item(id) / save_item(Item) / delete_item(id) -> Item     (delete returns it, for Undo)
export_items() / import_items()        -> counts, or null when cancelled
recent_places(module)                  -> [Place]
record_place(module, place)
user_data_notice()                           -> text once a damaged database was put aside
cross_references(module, book, chapter, verse)
passage_text(module, places)
```

## Components

From Ark UI (ADR 0010), styled with our classes. New to the app: `Menu` for the verse menu (highlight colours as a radio group) and the export and import menu, and `ToggleGroup` for the kind filters. Already in `components/ds`: `Dialog` (the verse menu as a sheet on phones, "Discard your changes?"), `Toaster` (Undo). Also new: `FloatingPanel` (the verse preview). The cross-reference panel is our own dock; fields and lists are plain elements.

## Mockup

The main UI design has boards for the Notes screen (desktop and phone list), the "Recent" chips and the "Add note" button. The design canvas "ma.a.lah notes and cross-references" is the reference for the rest:

| Page | Boards |
|------|--------|
| Marks and verse menu | Reader: verse menu and marked verses; Phone: verse menu; Marked verses, dark theme; A reference inside a footnote (with the floating previews) |
| Cross-references | Cross-references panel; Phone: cross-references; Phone: Treasury removed |
| Notes | Export, import and undo; Phone: edit a note; Phone: nothing yet; Leaving an unsaved note |

Each screen is compared with its board before it merges. A state with no board is pointed out to the owner when its screen is built.

## Shared files

The word study, view modes, reading options, search and downloads changes are planned at the same time or merged.

| File | Change here | Likely overlap |
|---|---|---|
| `app/src/components/reader/ChapterView.tsx` | verse button, marks, references in notes |
| `VerseMenu` (new, shared with word study) | our four items | word study | reading options, view modes, word study |
| `app/src/components/reader/{Dock,WordPanel}.tsx` | cross-reference dock, "Add note" | word study |
| `app/src/screens/{Reader,Parallel}.tsx`, `ParallelCell.tsx` | marks, dock, recent | reading options, view modes, word study |
| `app/src/components/reader/NavigateDialog.tsx` | Recent chips | none expected |
| `app/src/components/shell/nav.tsx`, routes | enable Notes | none expected |
| `app/src/ipc/{api,tauri,types,fake}.ts`, `generated/` | new types and calls; the fake's part in its own file | all |
| `src-tauri/src/lib.rs`, `crates/step-core/src/lib.rs` | commands, types, new modules | all |
| `crates/step-core/examples/make_bundled.rs`, bundled resources | TSK | downloads |
| `tools/passages/` and `crates/step-core` data file (new) | passage tables | none expected |
| `crates/jsword-rs/src/{sword,reference,osis}.rs` | ThML, references with a verse as context | word study (lexicon reading) |
| `app/src/styles/`, design system | highlight tokens, verse signs | reading options |
| ADR 0009, `THIRD-PARTY-NOTICES.md`, `milestones.mdx`, `screens.mdx`, help page | entries | all |

`settings.rs` and `view.rs` are not changed.

Suggested order: after reading options, which reshapes `ChapterView`. The core PRs (A and B) touch little that others do and can run at any time.

## Risks

- An entry may hold thousands of verses' worth of references: the preview is read only when a reference is chosen, and the render time of the longest entry is measured.
- TSK has a few invalid bytes, which are replaced, and about 420 `sync` and a few stray `<See ...|>` pieces that are not markup.
- Mapping between numberings can move or drop a verse; the anchor keeps the original key, so nothing is lost.

## Open questions

Each has the answer the plan assumes.

1. Highlights: **whole verses, in four colours** (four colours chosen by the owner, 2026-12-27). The screens page lists highlights as not planned; the board and the draft spec have them.
2. TSK: **comes with the app, removable**.
3. Export and import of notes are **in this change**, as the only protection against losing them.
4. Recent places are **in this change**.
