# Proposal

## Why

STEP lets a reader change how the text is laid out and colour words by their grammar. The app has only red letters, verse numbers and Study marks. The M3 milestone lists display switches, morphology colouring and a dyslexia-friendly option.

## What Changes

- Two display switches in Settings, named as in STEP: **Headings** (on by default) and **Verses on separate lines** (off). STEP's version reference is left to the view modes change, since STEP only writes it where versions are stacked (owner, 2026-12-27).
- **Grammar** (off by default): the line below a word that has a Strong's number also shows its verb grammar, as in STEP. In Greek its shape is the tense and its colour the mood; in Hebrew its shape is the form and its colour the kind of stem. There is a key under the top bar, a switch in the top bar and one in Settings. This replaces the coloured first letter of the design (owner, 2026-12-26).
- **Change the marks**, as in STEP (owner, 2026-12-27): choose each line shape and colour, switch a tense, mood, form or stem off, pick one of STEP's ready-made sets or save your own, tint passive and middle verbs, colour nouns by gender and number, and swap what shape and colour show. It uses the Ark UI Color Picker.
- **Dyslexia-friendly font** (off by default): the OpenDyslexic font for English text, as STEP does it. Greek and Hebrew keep their fonts.

Grammar needs morphology codes. The KJV has its own for the whole New Testament and for Old Testament verbs, and OSHB and the tagged Greek texts have theirs. The included BSB has none of its own but gets the codes matched from the Hebrew and Greek (issue #116, done since this plan was written). The ASV has none, so it shows nothing there.

Out of scope: copy with options (it needs a verse picker, copyright lines and cross-references, so it is its own later change), sharing or importing saved sets, STEP's wave line and free reordering of rows, the notes and references switch (the notes and cross-references change), STEP's other ways to view versions together, interlinear, interface language, line spacing and reading-font choice.

Milestone: M3.

## Capabilities

### New Capabilities
- `grammar-marks`: grammar shown by the line below a word, and the editor that changes the marks.

### Modified Capabilities
- `chapter-reading`: the new display switches and the dyslexia-friendly font apply to the text.
- `app-settings`: four new switches, the chosen marks and saved sets are kept.

## Impact

- `step-core`: the new settings; each word of the view tree gains optional grammar read from its codes. No Tauri dependency.
- `app`: Settings, the top bar, the chapter renderer, Parallel, styles and the fake `Api`.
- New font package `@fontsource/opendyslexic` (SIL Open Font License 1.1), added to `THIRD-PARTY-NOTICES.md`.
- Docs: screens, milestones and design-system pages.
