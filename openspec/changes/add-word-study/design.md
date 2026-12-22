# Design

## Approach

**Where the code lives.** Strong's numbers, lexicon lookup and morphology are a `study` area of `step-core` (no Tauri). It uses `jsword-rs` for reading entries (`read_entry_doc`, from `add-tei-parser`). `src-tauri` adds two read-only commands, and the React app adds the word panel and word selection in the Reader.

```mermaid
flowchart LR
  R["Reader: word tap"] --> P["WordPanel"]
  P -->|"get_lexicon_entry(G509)"| T["src-tauri commands"]
  P -->|"expand_morphology(codes)"| T
  T --> S["step-core: study"]
  S --> J["jsword-rs: Module.read_entry_doc"]
  S --> D[("built-in tables:<br/>Robinson, Hebrew")]
```

**Nothing new in the chapter.** The Reader's view tree already has `Inline::Word { strongs, lemma, morph, children }`. The panel gets what the tapped word carries, so no command asks "what is at this word", and the panel works the same in Single and Parallel.

### Strong's numbers

`StrongsNumber { language: Greek | Hebrew, number: u32, suffix: Option<char> }` in `step-core`, with `parse` (accepts `G509`, `g0509`, `H07225`, `strong:G25`, `H1234a`) and `display` (`G509`: letter, number without zeros, suffix kept). One type serves word study and search (`add-search`), so "zero-padded numbers are the same number" is written once. The lexicon is asked with `read_entry_doc("G509")`; `jsword-rs` already turns that into the module's own key (`00509`, `0509` or `G0509`) as JSword's `external2internal` does. Extended Strong's letters are kept in the number but ignored for the lexicon lookup (the lexicons are keyed by number).

**Which lexicon.** The installed lexicon modules that declare `Feature = GreekDef` (or `HebrewDef`) in their conf; the first by module id, with the bundled one winning if several are installed. Choosing between lexicons is M3 (the Library would need a setting). If none is installed the panel says so.

### Lexicon entry

`get_lexicon_entry(strongs) -> LexiconEntry`:

```
LexiconEntry {
  module, moduleName            // "StrongsGreek", for the "Lexicon: … installed in Library." line
  number                        // "G509"
  headword?, transliteration?, pronunciation?
  etymology?: Piece[]           // "from G507" with the number as a link
  meaning: Piece[]
  renderings?: string           // the text after ":--" (Strong's list of how the KJV renders the word)
}
Piece = Text(string) | Link(number)
```

Built from the entry document of `add-tei-parser`:

- **Greek** (TEI): headword is the first `orth` with no `type`; transliteration the `orth` of type `trans`; pronunciation the `pron` with its braces removed. The `orth` of type `writing` (an old Latin-letter spelling of the Greek) is not shown. The definition text comes from `def`.
- **Hebrew** (plain text): the first line is `776  'erets  eh'-rets`: number, transliteration, pronunciation. The definition is the text after the blank line. No headword in Hebrew letters exists in this module, so the panel shows the transliteration as the headword and the tapped word's own text. That is a limit of the module, not of the app.
- **Line wraps** inside the definition are collapsed to one space. Nothing else about the text changes.
- **`renderings`**: the text after the first `:--`. In the mockup this is the "KJV renders" row. It is not an index lookup: Strong's own entries end with the list of English words the KJV uses (`:--from above, again, from the beginning, the top.`). If the entry has no `:--`, there are no renderings and the whole text is the meaning.
- **`etymology`**: the first clause, up to the first `;`, when it contains at least one Strong's number ("from 507", "apparent contracted from 226 in the demonstrative sense of entity"). Otherwise there is none and that clause stays in the meaning (StrongsHebrew's "from an unused root probably meaning to be firm" has no number). This is a heuristic on text with no markup, and it is tested against every entry of both lexicons: the reassembly (etymology, meaning and renderings put back with their `;` and `:--`, line wraps collapsed) must equal the source text for all of them, which is what the spec requires.
- **Links**: numbers in the etymology clause and in lines of the form `see GREEK for 25` or `see HEBREW for 0226` (the word names the language, which can differ from the lexicon's) become `Link`. A link is only made if the lexicon has that entry; otherwise it stays text.

Entry 00000 (the introduction) is never a result of a number.

**Cost.** A lookup is a binary search over the index and a read of one compressed block, which `jsword-rs` already caches for the last block. Target: under 50 ms including the document build, measured in the PR.

### Morphology

`expand_morphology(codes: string[]) -> Morphology[]`. A code is whatever the word carries after its prefix: `robinson:V-IAI-3S`, `sb:`-prefixed codes (STEP strips both), `oshm:HVqp3ms`. The scheme prefix chooses the table: `robinson` and `sb` → Greek, `oshm` → Hebrew; a code with no or an unknown prefix is tried as Greek if it contains `-` or is a Greek part-of-speech code, otherwise as Hebrew if it starts with `H` or `A` followed by a function letter, otherwise reported as unknown.

```
Morphology =
  Expanded { code, scheme, parts: [{ label?: "Prefix" | "Word", rows: [{label, value}], sentence?: string }] }
  | Unknown { code, reason }
```

**Greek table.** STEP's `robinson_morphology.csv` has one row per code and groups of columns: the specific value per field (Function, Tense, Voice, Mood, Person, Case, Number, Gender, Extra), the same fields explained in words ("it was happening in the past"), a sentence ("an ACTION that was happening - done by a person or thing being discussed", with capitals marking emphasis) and an example. The panel shows the specific values as labelled rows, in the CSV's order, skipping empty fields, and the sentence below them with the capitalised words in bold and lower-cased. The "explained" columns and the examples are not shown in M2b (the mockup has no place for them; they could be shown on hover later). A script, `tools/morphology/build.py`, reads a STEP checkout and writes `crates/step-core/data/morphology-greek.json` with only those fields. Its size is measured (expected a few hundred KB) and given in the PR. Only the data file is committed, not the CSV (ADR 0009's rule for modules, applied to STEP's data).

**Hebrew table.** `tos_morph.js` is not a table of finished sentences. It holds, per field, a map from a code letter to a number, and a `txtArray` of 400-odd English strings those numbers point to. STEP's own code in `step.util.js` and `view_quick_lexicon.js` assembles the words. The same script writes `morphology-hebrew.json` (letter maps and strings), and `step-core` assembles a code the same way, field order by part of speech following the Open Scriptures morphology guide. The code `HVqp3ms` reads: Hebrew, Verb, qal, perfect, 3rd person, masculine, singular. Prefixes are separated by `/` and each part is expanded alone (`HTd/Ncmpa`: definite article, then a common masculine plural noun, absolute).

This is the biggest piece of work in the change after search, which is why Hebrew is its own PR (tasks 3) and can be dropped to M3 without touching the rest: a Hebrew word then shows its raw code with the "cannot be expanded" note, which the spec already allows.

**Coverage first.** Before the Greek table is committed, the codes used in real Bibles are counted (task 1.1): the MorphGNT and Tisch codes against STEP's table and against the CrossWire Robinson module. The decision rule, written before the numbers are known: STEP's table alone if at least 99.5% of the *occurrences* of codes in those Bibles are in it; otherwise the missing codes are listed and the CrossWire Robinson module (which has 361 codes STEP's lacks, and 415 the other way) is read as a fallback table that the user imports. The module's licence text is inconsistent (the conf says CC BY-SA, its distribution licence line says 4.0, its notes say 3.0), so it would never be bundled: it would be an optional import.

**Unknown codes.** An unknown code gives `Unknown { code, reason }`, the raw code is shown, and nothing is guessed (as in the "unknown code" board).

### Word panel (app)

`WordPanel` follows the boards `Word`, `Word-Morphology`, `Word-Unknown-Code` and `Word-Phone`:

- Header "Word study" with a close button; "Tapped in John 3:3: 'again'"; the headword in Gentium Plus (Greek) or Noto Serif Hebrew; transliteration; chips for each Strong's number (the chosen one in the accent colour) and a chip with the part of speech.
- Tabs **Lexicon** and **Morphology**. The mockup also has **Verses** and an **Add note** button: those are M3 (screens table), so the real panel has two tabs and no such button. This is a deliberate difference from the board, and is listed for the owner's review.
- Lexicon tab: the meaning, then rows "Strong's" (`G509, from G507` with the link), "KJV renders" (always named so: the list is Strong's own and is about the KJV's English words, whichever Bible is open), and, when search exists, "In the New Testament: 13 verses". The mockup's "Parsing" row repeats the Morphology tab's headline for a Greek word: shown when the word has a Greek code, as the code and its part of speech. The "Search G509" button comes with `add-search` (PR F); until it is merged the button and the count row are not rendered.
- Footer lines name the sources: "Lexicon: Strong's Greek Dictionary, installed in Library." (the module's description) and "Morphology: the app's built-in table."
- Selected word: the Reader marks it with the existing highlight wash from the board (`mark` style of the design system). The selection is component state, not in the URL.
- Narrow windows: below 992 px a bottom sheet (the design's phone sheet). The sheet is part of the responsive layout, not of the M4 phone-only gestures (no swipe-to-dismiss; a close button and Escape).

**Words in the Reader.** Today `Word` is a `span` with data attributes. With data it becomes interactive: a `span` with `role="button"`. Not every word can be a tab stop (Psalm 119 has about 2,400). So the chapter text is one tab stop with a roving `tabindex`: the focused word has `tabindex=0`, the others `-1`; Left and Right move to the previous and next word that has data, Enter and Space open the panel, Escape closes it and returns focus. A mouse or a touch is a plain click handler. Words without data are not buttons and have no hover style, and with Study marks off no word is. The roving logic is a small hook (`useRovingWords`) with its own tests.

**Study marks off.** Word study is part of the Study marks mode (owner, 2026-12-22): with Study marks off no word is interactive and the text is clean, with no hover style and no keyboard stops. The line below a word is then also the sign that the word can be tapped. If the user turns Study marks off while the panel is open, the panel closes.

### Commands and types

| Command | Returns | Notes |
|---|---|---|
| `get_lexicon_entry(strongs)` | `LexiconEntry` | Fails with `no_lexicon` (names the missing language) or `no_such_entry`. |
| `expand_morphology(codes)` | `Morphology[]` | Never fails for an unknown code (it is a value). |

Both are read-only and take plain strings, never paths. TypeScript types come from `ts-rs`, as for the reading types. `Api` and the fake `Api` get the two methods; the fake returns a few invented entries (not Strong's text).

## Decisions

- **Panel gets the word's data from the view tree, not from a lookup command.** No second parse, and Parallel works unchanged.
- **STEP's tables, not the CrossWire module, as the default.** Owner's instruction ("do the method official STEP did"); the module is only a possible fallback, never bundled.
- **No headword invented for Hebrew.** StrongsHebrew has none; the transliteration stands in.
- **Etymology and renderings are parts of the same source text**, split by two plain rules and proved by reassembly, so the "match the source" requirement stays testable.
- **Words without data are not interactive**, instead of opening an empty panel.
- **English only.** STEP translates its morphology text through a message bundle; ours is English until the app has a translation system.

## Questions for review

Defaults are what the tasks assume.

1. **Hebrew morphology in M2b or later?** Default: in M2b, as the last PR, so it can be moved to M3 if it grows.
2. **A word with no data:** not tappable (default), or opens a panel that says "no word data" (the earlier spec).
3. **Study marks off:** settled by the owner (2026-12-22): no tapping, the panel only works with Study marks on.
4. **The mockup differences** listed above: two tabs and no "Add note" in M2b; the mockup has no board for a word with several numbers, for a Hebrew word, for a missing lexicon, for a loading state, or for the keyboard focus on a word. The plan fills those with design-system parts and the owner is asked to look at the real screens.

## Risks

- **The Hebrew assembly** copies logic from STEP's JavaScript, which has no tests. Mitigation: it is checked against every code that appears in OSHB (the fixtures have a few chapters; the full module, kept outside the repository, has all of them), and every code that cannot be expanded is listed.
- **The etymology/renderings split** is a heuristic. Mitigation: the reassembly test on every entry of both lexicons, and a fallback to "everything is the meaning".
- **Bibles that tag words with a Strong's number the lexicon lacks** (a number past the end, a number from another scheme): shown as "no entry for G9999", not an error.
- **Roving focus in a long chapter** is easy to get wrong with screen readers. Mitigation: an axe check in tests, and a manual pass with the keyboard in the PR.
- **Data size in the installer.** The Greek table is a few hundred KB, measured and reported; the Hebrew one is small.
