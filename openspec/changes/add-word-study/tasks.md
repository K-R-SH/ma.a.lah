# Tasks

Work is split into three PRs (B, C and D; the letters run through all three M2b changes, `add-tei-parser` being A), after PR A has merged. Each waits for the previous one. No code is written before the plan is approved.

## 0. Before code
- [x] 0.1 You review this plan and answer the questions in `design.md`

## 1. step-core: lexicon and Greek morphology (PR B)
- [x] 1.1 Measure coverage first: list the morphology codes used in the Bibles that carry them (Tisch and MorphGNT, kept outside the repository), count occurrences found in TEGMC and in the CrossWire Robinson module (the Tisch fixture gives 99.6% for TEGMC). Put the numbers in the PR
- [x] 1.2 Apply the rule in `design.md` (TEGMC alone at 99.5% of occurrences, otherwise a user-imported Robinson fallback) and record the result in `design.md`
- [x] 1.3 `tools/morphology/build.py`: reads a checkout of STEPBible-Data, writes `crates/step-core/data/morphology-greek.json` (and, in PR D, the Hebrew file) with only the fields the panel shows and a header naming source, licence and changes; deterministic; the raw files are not committed; size reported
- [x] 1.4 The CC BY 4.0 credit for the STEPBible-Data tables ("STEP Bible", Tyndale House Cambridge, link, note of changes) in `THIRD-PARTY-NOTICES.md` and in the panel's source line
- [x] 1.5 `StrongsNumber` (`parse`, `display`, equality of padded forms, suffix letters) with tests for `G509`, `g0509`, `H07225`, `strong:G25`, `H1234a`, junk
- [x] 1.6 `get_lexicon_entry`: pick the lexicon by `GreekDef` or `HebrewDef`, build `LexiconEntry` from the entry document (headword, transliteration, pronunciation, etymology, meaning, renderings, links), errors `no_lexicon` and `no_such_entry`
- [x] 1.7 Reassembly test over every entry of both lexicons (fixtures in CI, complete modules when `JSWORD_RS_MODULES` is set): etymology, meaning and renderings put back equal the source text with markup removed and wraps collapsed
- [x] 1.8 `expand_morphology` for Greek codes, with and without the scheme prefix; unknown codes and several codes
- [x] 1.9 TypeScript types for the new types; error codes
- [x] 1.10 Tests with the fixture modules; a bound on a lexicon lookup (the figure on the full modules goes in the PR)

## 2. src-tauri and the word panel (PR C)
- [x] 2.1 Commands `get_lexicon_entry` and `expand_morphology` (no new permission), `Api`, the Tauri implementation and the fake `Api`
- [x] 2.2 Roving focus hook and interactive words in the Reader (words with data only, and only with Study marks on; the panel closes when Study marks go off), mark on the chosen word, Parallel included
- [x] 2.3 `WordPanel`: header, chips for several numbers, Lexicon and Morphology tabs, rows, links between entries, source lines, empty and error states (no lexicon, no entry, unknown code, no morphology), docked under the text (`Dock`: grip, height kept, one column under 960 px)
- [x] 2.4 Tests: panel content for a Greek and a Hebrew word, several numbers, link to another entry, missing lexicon, unknown code, keyboard path (Tab, arrows, Enter, Escape, focus returns), axe check, no reading-position change on open and close
- [x] 2.5 Compare the real screens with the boards `Word`, `Word-Morphology`, `Word-Unknown-Code`, `Word-Phone` at 1360 px and 390 px (screenshots in the PR); list what the boards do not show (several numbers, Hebrew, missing lexicon, loading, focus)
- [x] 2.6 The `chapter-reading` spec change: tap opens word study (the delta keeps the old scenario name "Word tap before word study" because the validator requires it; rename the scenario when the change is archived); update the screens page and the milestones page

## 3. Hebrew morphology (PR D)
- [ ] 3.1 Measure on the full OSHB module (kept outside the repository): every code and how often it occurs, split at `/`, against TEHMC. On the fixture 87% of occurrences expand; list the missing codes (for example `HNp`, `Sp1cs`, `HTa`) with their counts
- [ ] 3.2 Extend the script to write `morphology-hebrew.json` from TEHMC; the notice from 1.4 already covers it
- [ ] 3.3 For each missing code that matters, an explicit mapping rule written in `design.md` (or "shown as unknown"); no silent guessing. If the gaps are too many, add `tos_morph.js` assembly for those codes as the fallback and say so in the PR
- [ ] 3.4 Lookup in `step-core`: split at `/`, put the language letter back on later parts, label the parts (prefix, word, suffix), unknown parts keep their raw code
- [ ] 3.5 Panel: parts under their own headings; tests with `oshm:` codes from the fixtures, including a prefix and a suffix
- [ ] 3.6 Real-screen check on a Hebrew word (right to left headword and text), compared with the nearest board and a note on what the boards lack

## 4. After `add-search` (done in that change's PR F)
- [ ] 4.1 "Search G509" button and the verse-count row, wired to search; hidden when the Bible has no index yet
