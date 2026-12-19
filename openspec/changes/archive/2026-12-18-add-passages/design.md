# Design

## Approach

- One type, `Passage`: a sorted list of non-overlapping, non-adjacent ordinal ranges in one versification. It replaces JSword's bitwise, ranged, distinct and rocket passages, which differ only in speed.
- Parsing reuses the reference parser: a list is split on `,;` and whitespace, and each range takes the one before it as its base, so `John 3:16-18; Romans 1` and `Gen 1:1, 3` read as JSword reads them.
- Printing matches `getName()` and `getOsisRef()` of JSword's `RangedPassage`, including its preferred names (`Revelation of John`).
- Set operations (union, intersection, difference) require one versification; a mismatch is an error, never a guess. Mapping a passage to another system is `mapping::map_passage`.

## Notes

- A short-book introduction (`Obadiah 0`) prints as JSword prints it and reads back as chapter 1 verse 0, so it does not round-trip by name. The test says so.
