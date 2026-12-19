# Tasks

## 1. Systems and keys
- [x] 1.1 Dump the 19 systems from JSword and load them as data
- [x] 1.2 Ordinals, last chapter and verse, validation
- [x] 1.3 Keys that carry their versification; mixing systems is an error

## 2. References
- [x] 2.1 Book names and abbreviations (`BibleNames.properties`)
- [x] 2.2 Parsing: ranges, lists, chapter-only and book-only forms
- [x] 2.3 Printing: names and OSIS references
- [x] 2.4 Golden corpus of 6,283 references: ranges, names and OSIS references identical to Java, including 436 errors

## 3. Verse mapping
- [x] 3.1 Port the mapper and the 18 tables
- [x] 3.2 Golden test over 342 system pairs
- [x] 3.3 Document the deliberate differences (see Design)

Not done: offset entries (`+1`, `-2`) in mapping tables. No bundled table has one. Add them if a future table does.

## 4. Module versification
- [x] 4.1 The module's `Versification` setting picks the system; unknown falls back to KJV
