# Design

## Context

STEP's data is `step-core-data/.../augmentedStrongs/augmented_strongs.txt` (4,607 lettered numbers). STEP reads it in `StrongAugmentationServiceImpl`, and STEPBible/jsword applies it in `ZVerseBackendDStrong` while reading a verse, before display and indexing.

Each entry is a lettered number with its verses (`@References`, and `@LXXRefs` for the Greek Old Testament).

- The default letter of a number is the entry marked `*`, or else the one with most references. Its references are not needed.
- Every other letter lists its verses. A trailing `A` to `I` limits it to the 1st to 9th time the number appears in the verse; `-` before them means all times but those (7,909 references use this).
- `Exod.22.6(22.7)` is the Hebrew number, then the English one.
- A verse not listed gets the default.

## Decisions

- **Follow STEP's rules**, including replacing a letter the module already has.
- **Map verses properly.** English references are looked up in KJV numbering through our versification mapping, Hebrew ones for Bibles in the Leningrad or MT numbering. STEP matches by verse name only.
- **Greek Old Testament.** STEP uses `@LXXRefs` for three named modules. We use it for any Greek number in the Old Testament, since the reader may install another LXX.
- **Show the lettered number** (`G2424I`) wherever the app shows a word's number, as STEP adds the letter to the number itself. The letter is written onto the number as the verse is read, so every reader of the verse has it; a letter the module had is replaced.
- **One place** in `step-core` works out the letters of a verse, used by reading, parallel, interlinear, verse words, related verses and indexing.
- **Pack the data** with a script in `tools/lexicon`, dropping the default letter's references.
- **Case of the letter.** Letters are kept as capitals, except under H2148, H4918 and H5838, where STEP tells people apart by `V` and `v`.
- **Index** holds both the plain and the lettered number (it already does for modules with letters). Bump the index version.

## Checks already made (2027-01-02)

- Where TAHOT or TAGNT give a letter for a verse, STEP's table agrees for 99.89% of Greek and 99.65% of Hebrew cases (verses where the table separates occurrences left out).
- 6 Greek and 25 Hebrew letters in the table have no sense in our lexicon. The panel opens the first sense for those.

## Risks

- Occurrences are counted in the module's word order, so a translation that reorders words can swap two meanings of one number in a verse. STEP has the same limit.
- Psalm titles are kept with verse 1 in modules but may be numbered apart in the table. Test Psalm 51.

## Testing

`tools/golden/AugmentDump.java` records what STEP's Java gives for every verse its table lists, in KJV, NRSV and MT numbering and for the Greek Old Testament, each number three times. All 64,771 verses match; a sample is committed as a golden test.
