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

**Source: STEPBible-Data (CC BY 4.0).** Both tables are published by STEP in the data repository that its own app is built from. The files are tab-separated text with records separated by `$` lines. Each record is: the code and its labelled fields (`Function=Verb; Tense=Imperfect; Voice=Active; …`), a one-line summary, a sentence in plain English (capitalised words mark emphasis, as in "an ACTION that was happening - done by a person or thing being discussed") and an example. A script, `tools/morphology/build.py`, reads a checkout of the repository and writes `crates/step-core/data/morphology-greek.json` and `morphology-hebrew.json` with the labelled fields and the sentence (not the examples, for which the panel has no place). Sizes are measured and given in the PR. The raw files are not committed (the repository asks that its files are not reposted); the derived files carry a header that names the source, its licence and that they were reformatted. This replaces the earlier plan to use `robinson_morphology.csv` and `tos_morph.js` from the STEP code repository: TEGMC has the same 1,645 Greek codes as that CSV (1,644 identical), and TEHMC is a ready table for Hebrew, so no code has to be ported from STEP's JavaScript.

**Greek.** An exact lookup. The panel shows the labelled fields as rows, in file order, and the sentence below them with the capitalised words in bold and lower-cased. On the Tisch fixture the table expands 99.6% of code occurrences (1,576 of 1,582); `HEB` and `COND-K` are not in it.

**Hebrew.** The OSHB module's code `HR/Ncfsa` is a word of several parts joined by `/`: the first part carries the language letter, the others do not. TEHMC lists each part as its own code (`HR`, `HNcfsa`), so a code is split at `/` and each part is looked up with the language letter put back in front of the later parts. In a code of several parts, the last part that is not a pronominal or other suffix (`S…`) is labelled "Word", the ones before it "Prefix" and the ones after it "Suffix".

**Mapping rules.** An exact lookup wins. Only where it fails:

| OSHB writes | TEHMC has | Rule |
|---|---|---|
| `c`, common gender (`HSp1cs`, `HPp1cp`) | `b`, "either gender" (`HSp1bs`) | a `c` in the gender position is read as `b` |
| an infinitive with no state: `HVqc`, `HVqa` | `HVqcc`, `HVqaa` | the last letter is written twice |
| a proper noun with no gender: `HNp`, `ANp` | `HNpm`, `HNpf`, `HNpl` | rows "Function: Noun" and "Form: Proper", what the three share; no sentence |

**Fallback: Open Scriptures.** A part that STEP's table lacks, after the rules, is looked up in the Open Scriptures Hebrew Morphology (`parsing/Oshm.xml` of the OSHB project, CC BY 4.0, the source of CrossWire's OSHM module; owner's choice, 2026-12-22). It is built into `data/morphology-oshm.json`, so nothing has to be installed. It gives facts and no sentence: the rows are "Function" and "Details", and the source line names Open Scriptures. A part that neither table has keeps its raw code with a note that nothing is guessed. A code of which no part is known is reported as unknown.

**Measured on the whole OSHB module** (222,258 code occurrences, 2,540 different codes, split into 341,823 parts). STEP by exact lookup alone: 81.1% of occurrences expand completely, 87.7% of parts. With the three rules: 98.1% of occurrences and 98.7% of parts; 172 part codes are left (4,311 occurrences), mostly demonstrative pronouns, the `HTa` and `HTe` particles, dual cardinal numbers, cohortatives and rare verb stems. With the Open Scriptures fallback: every occurrence.

**Coverage first.** Before the Greek table was committed, the codes used in real Bibles were counted (task 1.1), on the complete modules kept outside the repository. The decision rule, written before the numbers were known: TEGMC alone if at least 99.5% of the *occurrences* of codes in those Bibles are in it; otherwise the missing codes are listed and the CrossWire Robinson module is read as a fallback table (an optional install, never bundled: its licence text is inconsistent, the conf says CC BY-SA, its distribution licence line says 4.0 and its notes say 3.0).

| Bible | Code occurrences | In TEGMC |
|---|---|---|
| Tisch | 137,098 | 99.74% |
| Byzantine (Byz) | 141,236 | 99.80% |
| WHNU | 139,762 | 99.82% |
| TR | 141,061 | 99.81% |
| Elzevir | 140,784 | 99.81% |
| Antoniades | 140,523 | 99.81% |
| MorphGNT | 137,554 | 95.96% |

(WHNU, Elzevir and Antoniades carry a second code on many words, `strongsMorph:G5719`, a Strong's number for a verb form. It is not a parsing code and is left out of these counts; the panel shows it as an unknown code with that reason.)

**Result.** Six of the seven pass, with 75 distinct codes missing in all, most of them one superlative or crasis form of a few occurrences (`A-NPM-S`, `COND-K`, `HEB`). MorphGNT fails: 5,549 of its 5,564 missing occurrences are eight pronoun codes without a person (`P-GS`, `P-GP`, `P-DP`, `P-AP`, `P-NS`, `P-AS`, `P-DS`, `P-NP`), which STEP's table has only as `P-1GS` or `P-GSM` and so on. By the rule, the table is the default and the fallback is built: a code the table lacks is looked up in an installed Robinson module (a lexicon that declares `Feature = GreekParse`), which has all of these; with it installed every code of all seven Bibles expands (100% on Tisch). Without it the code is shown as it is, with the reason. No hand-written supplement for the eight pronoun codes is made (owner, 2026-12-22): MorphGNT and the Robinson module are not bundled either, because of their licences, and without an installed Robinson module those codes are shown as unknown, with a line that says how to fix it.

**Unknown codes.** An unknown code gives `Unknown { code, reason }`, the raw code is shown, and nothing is guessed (as in the "unknown code" board).

### Word panel (app)

`WordPanel` follows the boards `Word`, `Word-Morphology`, `Word-Unknown-Code` and `Word-Phone`:

- Header "Word study" with a close button; "Tapped in John 3:3: 'again'"; the headword in Gentium Plus (Greek) or Noto Serif Hebrew; transliteration; chips for each Strong's number (the chosen one in the accent colour) and a chip with the part of speech.
- Tabs **Lexicon** and **Morphology**. The mockup also has **Verses** and an **Add note** button: those are M3 (screens table), so the real panel has two tabs and no such button. This is a deliberate difference from the board, and is listed for the owner's review.
- Lexicon tab: the meaning, then rows "Strong's" (`G509, from G507` with the link), "KJV renders" (always named so: the list is Strong's own and is about the KJV's English words, whichever Bible is open), and, when search exists, "In the New Testament: 13 verses". The mockup's "Parsing" row repeats the Morphology tab's headline for a Greek word: shown when the word has a Greek code, as the code and its part of speech. The "Search G509" button comes with `add-search` (PR F); until it is merged the button and the count row are not rendered.
- Footer lines name the sources: "Lexicon: Strong's Greek Dictionary, installed in Library." (the module's description) and "Morphology: STEP Bible (CC BY 4.0)." ("STEP Bible and Open Scriptures" when a part comes from the fallback).
- Selected word: the Reader marks it with the existing highlight wash from the board (`mark` style of the design system). The selection is component state, not in the URL.
- Layout: a **dock** under the text, the same in every width (boards `Word`, `Word-Morphology`, `Word-Unknown-Code`, `Word-Parallel`, `Word-Phone`). The first plan was a card beside the text with a sheet below 992 px. Built, the card squeezed the text to about 270 px at that width and made the top bar wrap to two rows, and the sheet dimmed the text. The dock is `position: sticky; bottom: 0` at the end of the text column, so it never covers the sidebar, it needs no change to the text width, and the page scrolls under it like any other page; at the end of the page it sits after the last verse. Its height is a state (default 330 px or 45% of a short window, least 180 px, most 70% of the window) changed by a drag on the grip or by keys, kept in `localStorage` (`maalah.dock-height`). From 960 px it has two columns, below that one, which is the phone layout; there is no Dialog and no focus trap (Escape closes it, and the focus goes back to the word). Opening it does not move the text, except that a word the dock would hide is scrolled up to just above it (`reveal`). Later, the card beside the text can be an option (M3).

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
- **STEP's published tables, not the CrossWire module, as the default.** Owner's instruction ("do the method official STEP did"); STEP's data repository is where the tables come from. The module is only a possible fallback, never bundled.
- **Strong's 1890 lexicons in M2b, STEP's in M3.** Owner's choice, 2026-12-22. STEP itself does not use these modules: its app loads its own lexicon files (the same data as TBESG and TBESH). Adding TBESG and TBESH later, with a picker, does not change this design, since the lexicon is already chosen by language.
- **No headword invented for Hebrew.** StrongsHebrew has none; the transliteration stands in.
- **Etymology and renderings are parts of the same source text**, split by two plain rules and proved by reassembly, so the "match the source" requirement stays testable.
- **Words without data are not interactive**, instead of opening an empty panel.
- **English only.** STEP translates its morphology text through a message bundle; ours is English until the app has a translation system.

## Questions for review

Defaults are what the tasks assume.

1. **Hebrew morphology in M2b or later?** Settled: in M2b, as the last PR (D). With TEHMC it is a table lookup plus a measured list of codes the table lacks, so it is smaller than first planned.
2. **A word with no data:** not tappable (default), or opens a panel that says "no word data" (the earlier spec).
3. **Study marks off:** settled by the owner (2026-12-22): no tapping, the panel only works with Study marks on.
4. **The mockup differences** listed above: two tabs and no "Add note" in M2b; the mockup has no board for a word with several numbers, for a Hebrew word, for a missing lexicon, for a loading state, or for the keyboard focus on a word. The plan fills those with design-system parts and the owner is asked to look at the real screens.

## Risks

- **Hebrew codes the table lacks.** On the whole OSHB module 1.9% of word occurrences have a part that TEHMC lacks, after the three listed rules. Open Scriptures describes those parts, without a sentence.
- **Licence terms of the data repository.** CC BY 4.0 asks for credit, a link and a note of changes, and asks that files are not reposted. Mitigation: only a derived file is committed, with a header and the notice; the raw files are read from a checkout.
- **The etymology/renderings split** is a heuristic. Mitigation: the reassembly test on every entry of both lexicons, and a fallback to "everything is the meaning".
- **Bibles that tag words with a Strong's number the lexicon lacks** (a number past the end, a number from another scheme): shown as "no entry for G9999", not an error.
- **Roving focus in a long chapter** is easy to get wrong with screen readers. Mitigation: an axe check in tests, and a manual pass with the keyboard in the PR.
- **Data size in the installer.** The Greek table is a few hundred KB, measured and reported; the Hebrew one is small.
