# Spec Delta

## Purpose
Find verses that contain given words or phrases in one Bible.

## ADDED Requirements

### Requirement: Word and phrase search
The app SHALL find verses containing the given words or phrase in one Bible, and the set of verses MUST be within the tolerance agreed against Java JSword on the recorded query list.

#### Scenario: Phrase
- **WHEN** the user searches for an exact phrase
- **THEN** the verses containing that phrase are listed

#### Scenario: Recorded queries
- **WHEN** the recorded query list is run
- **THEN** each result set is within the agreed tolerance of the recorded Java result set

### Requirement: Search within a range
The app SHALL limit a search to a book or passage range when asked.

#### Scenario: One book
- **WHEN** a search is limited to one book
- **THEN** only verses from that book are returned

### Requirement: Accent-insensitive matching
Search in original-language text SHALL match words with or without accents and vowel marks.

#### Scenario: Greek without accents
- **WHEN** the user searches a Greek word without accents
- **THEN** verses containing the accented form are found

### Requirement: Original-language word boundaries
The app SHALL split Hebrew and Greek text into words by the Unicode word-boundary rules (UAX #29) and then fold accents, vowel marks and cantillation marks, so that a bare word finds its pointed forms, and MUST fold marks before or by the tokenizer, never after a tokenizer that drops pointed words.

#### Scenario: Hebrew with vowel points
- **WHEN** the user searches a Hebrew word without vowel points
- **THEN** verses containing the pointed form, including forms joined by a maqaf, are found and match a brute-force scan of the same text

#### Scenario: Polytonic Greek
- **WHEN** the user searches a Greek word in plain letters
- **THEN** verses containing its accented or polytonic forms are found, including those the Java Lucene index misses

### Requirement: Footnote text in search
The app SHALL state whether footnote and note text is searched, and the choice MUST be the same for every Bible.

#### Scenario: Word only in a footnote
- **WHEN** a word appears only in a verse's footnote
- **THEN** the verse is returned or not as the documented choice says, the same way for every Bible

### Requirement: Background index building
The app SHALL build a missing search index in the background, show progress, and keep the UI responsive.

#### Scenario: First search
- **WHEN** the user searches a Bible that has no index yet
- **THEN** the index is built in the background with progress shown, and the search runs when it is ready
