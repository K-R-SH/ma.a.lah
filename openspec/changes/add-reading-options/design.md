# Design

Behaviour was read from STEPBible/step: `LookupOption.java`, `default.xsl`, `color_code_grammar.js`, `color_code_config.js`, `dyslexia11y.js` and `copy_text.js`.

## Settings

| Key in `settings.json` | Screen label | Default |
| --- | --- | --- |
| `headings` | Headings | on |
| `verseLines` | Verses on separate lines | off |
| `versionReference` | Version reference | off |
| `grammarColours` | Grammar colours | off |
| `dyslexiaFont` | Dyslexia-friendly font | off |

All are booleans and follow the existing rule: a missing or wrong value gets the default. The file version stays 1.

## Display switches

They are drawing rules in `ChapterView`, so `step-core` returns the same chapter for every setting and a switch needs no reload.

- **Headings** off leaves out heading blocks that are not canonical. A psalm title that is part of the text stays, as in STEP (`@canonical = 'true' or $Headings = 'true'`). The book introduction is not a heading and stays.
- **Verses on separate lines** puts a break before every verse number that does not already start its block. Paragraphs and poetry stay as the module marks them. It applies when verse numbers are hidden. Parallel already has one row per verse.
- **Version reference** draws `John 3:16 KJV` where the verse number is, whether verse numbers are on or off. STEP offers this for views with several versions; here it also works with one, which makes a screenshot or a selection say where it came from.
- Parallel's heading rows: a row that holds only hidden headings is not drawn.

## Grammar colouring

### What the colours mean

The design system and the grammar boards give five categories. STEP instead underlines Greek verbs by mood and tense, Hebrew verbs by stem and form, and colours nouns by gender and number, with an editor for all of it. This change follows the design: it is readable at a glance, needs no editor and works for both languages. STEP's scheme can be added later as another mode, since the codes stay in the view tree.

### Where the category comes from

`view.rs` adds `grammar: Option<GrammarKind>` to `Inline::Word`, set by a pure function over the word's `morph` codes, so Reader and Parallel get it and it is tested in Rust.

| Codes | Verb | Participle | Noun | Adjective | Pronoun |
| --- | --- | --- | --- | --- | --- |
| Greek (`robinson:`, `sb:`, bare) | `V-` | `V-` with mood `P` | `N-` | `A-`, `NUI` | `P- R- C- D- K- I- X- Q- F- S-` |
| Hebrew (`oshm:`) | `V` | `V` with form `r` or `s` | `N` | `A` | `P` |
| KJV verb numbers (`strongMorph:`) | any other form | form is a participle | | | |

- A joined Hebrew code uses the word part, found by the same rule as `hebrew_parts`; a suffix pronoun does not count. The coloured letter is still the first letter of the written word, which may be a prefix.
- A word with several codes takes the first that exists in this order: verb, participle, noun, adjective, pronoun.
- Other codes (article, particle, conjunction, preposition, adverb, unknown schemes such as `packard:` or `TOS:`) give no colour. Nothing is guessed from a Strong's number.

### Drawing

- The first grapheme (`Intl.Segmenter`, so a Hebrew letter keeps its points) after any leading punctuation goes in `span.ml-sw__l`; the word gets `data-grammar`. The CSS is already in `design-system.css`.
- Words are only wrapped for colour when grammar colours are on. With Study marks off they are not buttons, as now.
- A key under the top bar names the five colours, so colour is not the only explanation. In the text, colour is the only cue; the word panel's Morphology tab states the part of speech in words.
- When nothing on show has a category, the Grammar button is dimmed and pressing it says so, the same way Study marks do ("BSB has no grammar data here"). The saved setting does not change.

## Dyslexia-friendly font

Setting it marks the document root, and CSS puts OpenDyslexic first in the reading, interface and display font variables. STEP applies it to all English text and preserves other languages; here elements marked `lang="he"` or `lang="grc"`, Greek headwords and Hebrew text keep their fonts. The font is bundled, so it works offline. Its wider letters are checked at 390 px for the top bar, the tab bar and Parallel.

## Where the screens differ from the design

The boards have a Grammar button, the key, and a Grammar colours row in Settings. They have **no board** for the Headings, Verses on separate lines, Version reference or Dyslexia-friendly font rows, for any of those in the text, for the dimmed Grammar button or for Grammar in Parallel. The new rows follow the existing Settings rows. The phone board puts Grammar where Search is in the top bar; the bottom tab bar already has Search, so this follows the board.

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

1. Colour by **the design's five parts of speech**, or STEP's mood, tense and stem scheme?
2. Should this change also colour untagged Bibles such as the BSB by matching Strong's numbers (issue #116)? **No, #116 stays its own change**, and colouring will pick it up.
3. Version reference in the single-version Reader too (**yes**), or only beside other versions?
4. Copy with options **as its own later change**, after cross-references?
