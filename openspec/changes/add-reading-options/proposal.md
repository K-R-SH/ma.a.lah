# Proposal

## Why

STEP lets a reader change how the text is laid out and colour words by their grammar. The app has only red letters, verse numbers and Study marks. The M3 milestone lists display switches, morphology colouring and a dyslexia-friendly option.

## What Changes

- Three display switches in Settings, named as in STEP: **Headings** (on by default), **Verses on separate lines** and **Version reference** (both off).
- **Grammar colours** (off by default): the first letter of a word takes a colour for verb, noun, adjective, participle or pronoun, with a key under the top bar, a switch in the top bar and one in Settings, as the design's grammar boards show.
- **Dyslexia-friendly font** (off by default): the OpenDyslexic font for English text, as STEP does it. Greek and Hebrew keep their fonts.

Grammar colouring needs morphology codes in the Bible. The included BSB and the ASV have none, so it colours nothing there. The KJV has codes for the whole New Testament and for Old Testament verbs. OSHB and the tagged Greek texts have them.

Out of scope: copy with options (it needs a verse picker, copyright lines and cross-references, so it is its own later change), STEP's verb mood, tense and stem underlines and its colour editor, morphology matched by Strong's number for untagged Bibles (issue #116), the notes and references switch (the notes and cross-references change), STEP's other ways to view versions together, interlinear, interface language, line spacing and reading-font choice.

Milestone: M3.

## Capabilities

### New Capabilities
- `grammar-colouring`: words coloured by their part of speech.

### Modified Capabilities
- `chapter-reading`: the new display switches and the dyslexia-friendly font apply to the text.
- `app-settings`: five new settings are kept.

## Impact

- `step-core`: five settings; each word of the view tree gains an optional grammar category read from its codes. No Tauri dependency.
- `app`: Settings, the top bar, the chapter renderer, Parallel, styles and the fake `Api`.
- New font package `@fontsource/opendyslexic` (SIL Open Font License 1.1), added to `THIRD-PARTY-NOTICES.md`.
- Docs: screens, milestones and design-system pages.
