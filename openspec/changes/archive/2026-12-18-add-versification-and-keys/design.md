# Design

## Approach

- The 19 systems JSword registers are data, not code: `data/versifications.json` (made by `tools/golden/V11nDump.java`) lists books, chapters and last verses. Ordinals follow JSword: introductions to the Bible, the Old Testament and each book and chapter take slots, so a key is one `u32` plus its versification.
- Reference parsing is a port of `AccuracyType`, `VerseRangeFactory` and `PassageKeyFactory`, including the book-name tables (`data/BibleNames.properties`, copied from JSword) and its habit of retrying with `normalize()` and with spaces turned into `;`.
- **Verse mapping** ports `VersificationsMapper`, `VersificationToKJVMapper`, `QualifiedKey` and `FileVersificationMapping`. Each system has a table (`data/mapping/*.properties`) against KJVAPlus, the hub; A to B goes A to KJVAPlus to B. Keys are compared by ordinal and sub-verse part, as in JSword.
- The golden test maps every verse of every system into each of the other 18 (342 pairs, 12 million mappings) and compares one roll-up hash per pair with Java.

## Deliberate differences from JSword

- **Book introductions of a missing book.** JSword accepts chapter 0 verse 0 of a book a system lacks and returns a "verse" of that book held as ordinal 0 (for example Calvin `1Cor.0.0` into MT prints `1Cor`). The spec asks for an empty result when no mapping exists, so Rust returns empty. The golden file leaves these out and counts them. Such an introduction still passes through KJVAPlus on its way to a system that has the book (LXX `EpJer.0.0` to Orthodox), as in JSword.
- **Verses past the end of a chapter.** The Segond table names `Mark.10.53`, which Segond lacks; JSword prints it as written, Rust prints the verse its ordinal stands for (`Mark.11.0`). The golden file is normalised the same way.
- **JSword's own failure.** Synodal `1Kgs.18.34` into any system but KJVAPlus throws a `ClassCastException` in JSword (a range where a verse is cast). Rust returns `Error::Mapping`.
- **Offset entries** (`+1`, `-2`) are not read: no bundled table has one, and JSword drops the sign when it reads them.
- **Sub-verse parts** in user input (`Gen 1:1!a`) are parsed and ignored.

## Risks

- Names in KJVAPlus that JSword cannot read back (`T12Patr`, `Esther (Greek)`) behave the same in Rust. The golden reference corpus covers 10 systems; the round-trip test skips KJVAPlus for that reason.
