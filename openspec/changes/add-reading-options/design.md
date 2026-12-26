# Design

Behaviour was read from STEPBible/step: `LookupOption.java`, `default.xsl`, `color_code_grammar.js`, `color_code_config.js`, `dyslexia11y.js` and `copy_text.js`.

## Settings

| Key in `settings.json` | Screen label | Default |
| --- | --- | --- |
| `headings` | Headings | on |
| `verseLines` | Verses on separate lines | off |
| `versionReference` | Version reference | off |
| `grammarMarks` | Grammar | off |
| `dyslexiaFont` | Dyslexia-friendly font | off |

All are booleans and follow the existing rule: a missing or wrong value gets the default. The file version stays 1.

## Display switches

They are drawing rules in `ChapterView`, so `step-core` returns the same chapter for every setting and a switch needs no reload.

- **Headings** off leaves out heading blocks that are not canonical. A psalm title that is part of the text stays, as in STEP (`@canonical = 'true' or $Headings = 'true'`). The book introduction is not a heading and stays.
- **Verses on separate lines** puts a break before every verse number that does not already start its block. Paragraphs and poetry stay as the module marks them. It applies when verse numbers are hidden. Parallel already has one row per verse.
- **Version reference** draws `John 3:16 KJV` where the verse number is, whether verse numbers are on or off. STEP offers this for views with several versions; here it also works with one, which makes a screenshot or a selection say where it came from.
- Parallel's heading rows: a row that holds only hidden headings is not drawn.

## Grammar

### One line, not two marks

The Strong's line below a word already says "this word has data". With Grammar on, the same line also carries the verb grammar, so a word never has two marks. The owner chose this over the coloured first letter on 2026-12-26. It also avoids a fault of the first letter: the KJV tags whole phrases, so "and teach" would have coloured the "a" of "and".

A tagged word that is not a verb, or whose code the app does not know, keeps a thin quiet line while Grammar is on, so verbs stand out. With Grammar off the line is as today.

### What the line says

These are STEP's defaults (`cf.createC4` in `color_code_grammar.js`). The shapes are STEP's; the colours are the same hues, adjusted to our surfaces.

| Greek tense | Shape | | Greek mood | Colour |
| --- | --- | --- | --- | --- |
| Present | dashes | | Indicative | ink |
| Imperfect | arrows | | Imperative | red |
| Aorist | solid | | Subjunctive, optative | orange |
| Perfect, pluperfect | double | | Infinitive | blue |
| Future | dots | | Participle | magenta |

| Hebrew and Aramaic form | Shape | | Stem | Colour |
| --- | --- | --- | --- | --- |
| Perfect, sequential imperfect | short arrows pointing back | | Simple (Qal, Niphal, Hithpael) | ink |
| Imperfect, sequential perfect | arrows | | Intensive (Piel, Pual) | red |
| Jussive, cohortative | dash dot dot | | Causative (Hiphil, Hophal) | blue |
| Imperative | dash dot | | | |
| Infinitive | solid | | | |
| Participle | dashes | | | |

The same shape means different things in Greek and Hebrew, as in STEP, so the key follows the language on show. In Parallel with both languages it shows both.

| Colour | Light | Dark |
| --- | --- | --- |
| red | `#b81414` | `#d63a35` |
| orange | `#b87a00` | `#c29000` |
| blue | `#1548c8` | `#2f74ee` |
| magenta | `#d04fc3` | `#d96fd0` |

They were checked against both surfaces: at least 3:1 contrast, and told apart in simulated colour blindness. They become new tokens. The old `grammar-*` tokens for parts of speech and their CSS are removed.

### Where the grammar comes from

`view.rs` adds optional `grammar` to `Inline::Word`, with the language, the shape group and the colour group, set by a pure function over the word's `morph` codes. Reader and Parallel both get it, and it is tested in Rust.

- Greek (`robinson:`, `sb:`, bare): the second part of a `V-` code, without its leading digit: tense, voice, mood.
- Hebrew (`oshm:`): stem and form of a `V` code. A joined code uses the word part, by the rule of `hebrew_parts`.
- KJV Old Testament (`strongMorph:`): stem and form from `morphology-verbs.json`.
- A word with several codes takes the first verb code.
- Other schemes (`packard:`, `TOS:`) and stems outside STEP's groups give nothing. Nothing is guessed from a Strong's number.

### Drawing

- Each shape is a small repeating SVG background, tinted from the tokens, because CSS underlines have no arrows. It follows a phrase over a line break (`box-decoration-break: clone`).
- The chosen word keeps the saffron ledge, and related words keep their fill, over the grammar line.
- The lines show while Study marks are on. Pressing Grammar with Study marks off turns both on. Turning Study marks off hides both and keeps the Grammar setting.
- The key under the top bar shows every shape and colour with its name in plain words. Shape carries tense without colour; mood is told by colour alone in the text, and the word panel's Morphology tab says both in words.
- When no verb on show has a known code, the Grammar button is dimmed and pressing it says so, as Study marks do ("BSB has no grammar data here"). The saved setting does not change.

## Dyslexia-friendly font

Setting it marks the document root, and CSS puts OpenDyslexic first in the reading, interface and display font variables. STEP applies it to all English text and preserves other languages; here elements marked `lang="he"` or `lang="grc"`, Greek headwords and Hebrew text keep their fonts. The font is bundled, so it works offline. Its wider letters are checked at 390 px for the top bar, the tab bar and Parallel.

## Where the screens differ from the design

The grammar boards show coloured first letters and a key for parts of speech; they are replaced by the mockup of the line (KJV, Matthew 28, light and dark, phone size). There is **no board** for the desktop width, Hebrew, Parallel or the dimmed Grammar button, nor for the Headings, Verses on separate lines, Version reference or Dyslexia-friendly font rows and their effect in the text. The new rows follow the existing Settings rows. The phone board puts Grammar where Search is in the top bar; the bottom tab bar already has Search, so this follows the board.

## Shared files

The other M3 changes (notes and cross-references, word study, view modes, search, downloads) are likely to edit these too. Each addition here is a separate field, prop or block, to keep merges small.

- `crates/step-core/src/settings.rs`, `view.rs`, `parallel.rs`
- `app/src/ipc/generated/`, `types.ts`, `fake.ts`
- `app/src/screens/Settings.tsx`, `Reader.tsx`, `Parallel.tsx`
- `app/src/components/reader/ChapterView.tsx`, `ReaderBar.tsx`, `ParallelCell.tsx`, `ParallelGrid.tsx`
- `app/src/styles/app.css`, `design-system.css`
- `openspec/specs/chapter-reading`, `app-settings`
- `docs/content/docs/design/screens.mdx`, `vision/milestones.mdx`, `THIRD-PARTY-NOTICES.md`

The search change (`add-search-improvements`, planned at the same time) also edits `settings.rs` and the generated `Settings.ts` (it adds a stemming list), `src-tauri/src/lib.rs` and `app/src/ipc`. Whichever lands second rebases; the new settings here are independent booleans.

The view modes change should reuse `ViewOptions` rather than add a second set of switches.

## Open questions

The plan assumes the answer in bold.

1. Answered (owner, 2026-12-26): reuse the Strong's line and change its shape and colour as STEP does. Leave out STEP's background tints for passive and middle verbs and its noun gender and number colours (**yes, leave out**)?
2. Should this change also show grammar in untagged Bibles such as the BSB by matching Strong's numbers (issue #116)? **No, #116 stays its own change**, and Grammar will pick it up.
3. Version reference in the single-version Reader too (**yes**), or only beside other versions?
4. Copy with options **as its own later change**, after cross-references?
