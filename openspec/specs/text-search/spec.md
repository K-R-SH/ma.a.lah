# text-search Specification

## Purpose

Find verses that contain given words or phrases in one Bible.

## Requirements

### Requirement: Word and phrase search
The app SHALL find the verses of one Bible that contain all the given words (in any order) or the given words as an exact sequence, and list them in Bible order. The set of verses MUST equal an independent scan of the same text, and MUST be the same as Java JSword's for the recorded query list, except for the differences recorded and explained with the list (cases where JSword misses verses).

#### Scenario: Words
- **WHEN** the user searches the words `loved world` in Words mode
- **THEN** every verse containing both words, in any order and not necessarily next to each other, is listed, and no other

#### Scenario: Phrase
- **WHEN** the user searches `born again` in Phrase mode
- **THEN** the verses containing those words next to each other in that order are listed, and a verse with "born" and "again" apart is not

#### Scenario: Recorded queries
- **WHEN** the recorded query list (words, phrases, accents, Hebrew, case) is run on the test modules
- **THEN** each result set equals the brute-force scan, and equals JSword's or is a superset of it listed in the recorded differences

#### Scenario: Nothing found
- **WHEN** no verse matches
- **THEN** the screen says no verse contains the words in that Bible and names the scope, and does not show an empty list without a reason

#### Scenario: Empty query
- **WHEN** the field is empty or has only spaces or punctuation
- **THEN** no search runs and no error is shown

### Requirement: Exact words
The app SHALL match whole words only, case-insensitively, and MUST NOT stem words, drop common words, or read operators or wildcards in the query: `love` does not find `loved`, a phrase may contain `the` and `to be`, and `*`, `AND` and quotes in the text are ordinary text.

#### Scenario: No stemming
- **WHEN** the user searches `love` in Words mode
- **THEN** a verse that has only `loved` or `loves` is not listed

#### Scenario: Common words
- **WHEN** the user searches the phrase `to be`
- **THEN** verses containing that sequence are listed

### Requirement: Search within a range
The app SHALL limit a search to the whole Bible, the Old Testament, the New Testament, or a book or passage range typed as a reference (`John`, `Gen-Deut`, `Mt 5-7`, `John 3:16-18`), using the module's own verse numbering.

#### Scenario: One book
- **WHEN** a search is limited to one book
- **THEN** only verses from that book are returned

#### Scenario: Passage range
- **WHEN** a search is limited to `Mt 5-7`
- **THEN** only verses of those three chapters are returned

#### Scenario: Range not understood
- **WHEN** the scope text is not a reference or names a book the Bible lacks
- **THEN** a message says what was typed and what the Bible has, the previous results stay, and no search runs

#### Scenario: Testament the Bible lacks
- **WHEN** the Old Testament is chosen in a Bible that has only the New Testament
- **THEN** the screen says the Bible has no text there, not that nothing was found

### Requirement: Accent-insensitive matching
Search SHALL match words with or without accents, whatever the script: Latin and Greek accents and diacritical marks, Hebrew vowel points and cantillation marks, and the final form of Greek sigma.

#### Scenario: Greek without accents
- **WHEN** the user searches a Greek word without accents
- **THEN** verses containing the accented or polytonic form are found

#### Scenario: Latin accents
- **WHEN** the user searches `Jose` in a Bible whose text has `José`
- **THEN** verses containing `José` are found

#### Scenario: Marks in other scripts are kept
- **WHEN** a Bible's script uses combining marks as part of letters (Arabic or Devanagari vowel signs)
- **THEN** words are not changed by the folding

### Requirement: Original-language word boundaries
The app SHALL split text into words by the Unicode word-boundary rules (UAX #29) and then fold accents, vowel marks and cantillation marks, so that a bare word finds its pointed forms, and MUST fold marks before or by the tokenizer, never after a tokenizer that drops pointed words. A maqaf (U+05BE) separates words.

#### Scenario: Hebrew with vowel points
- **WHEN** the user searches a Hebrew word without vowel points
- **THEN** verses containing the pointed form, including forms joined by a maqaf, are found and match a brute-force scan of the same text

#### Scenario: Polytonic Greek
- **WHEN** the user searches a Greek word in plain letters
- **THEN** verses containing its accented or polytonic forms are found, including those the Java Lucene index misses

### Requirement: What text is searched
The app SHALL search the text of the verse as read: its words and the headings that are part of the verse (a psalm title in Hebrew numbering), and MUST NOT search footnote and cross-reference text, alternate readings, or section headings that are not part of the verse. The choice MUST be the same for every Bible and be stated in the app's help.

#### Scenario: Word only in a footnote
- **WHEN** a word appears only in a verse's footnote
- **THEN** the verse is not returned, for every Bible

#### Scenario: Psalm title
- **WHEN** a word appears only in a psalm title that the module marks as part of verse 1
- **THEN** verse 1 is returned

### Requirement: Results
The app SHALL show the number of matching verses, and the verses in Bible order with their reference, the Bible's name and the verse text with the matched words marked, and MUST show 25 verses a page, with Previous, Next, the page numbers and which page of how many is shown, so that a very common word does not build a list of thousands. A changed search MUST start at its first page. Coming back to Search MUST show the last search, its page and its scroll position again, unless it was cleared. When the typed text reads as a reference with a number, the app MUST offer to go there. Choosing a result MUST open the Reader at that verse in that Bible. The count MUST be announced to assistive technology when it changes.

#### Scenario: Marked words
- **WHEN** results are shown for `born again` in Phrase mode
- **THEN** in each verse the words `born again` are marked, and for Words mode each matched word is marked

#### Scenario: Many results
- **WHEN** a search matches 3,000 verses
- **THEN** the count says 3,000, 25 verses are listed, and the page controls show page 1 of 120

#### Scenario: Coming back
- **WHEN** the user opens a result and then chooses Search again
- **THEN** the same words, options, page and scroll position are shown

#### Scenario: A reference typed as words
- **WHEN** the user searches `John 3:16`
- **THEN** a banner offers "Go to John 3:16", and "Nothing found" is not shown when no verse holds those words

#### Scenario: Open a result
- **WHEN** the user chooses John 3:3 in the list
- **THEN** the Reader opens at John 3:3 in the Bible that was searched

#### Scenario: Long verse
- **WHEN** a verse is longer than the row
- **THEN** the shown text is cut around the first match with an ellipsis, never so that the match is hidden

### Requirement: Search index
The app SHALL keep one search index per Bible in the app's data folder, build it in the background without blocking the window, show progress, and run a waiting search as soon as the index is ready. A Bible's index MUST be built after the Bible is installed or imported, and when a search needs a missing one. An index MUST be dropped when its Bible is removed or replaced, and rebuilt from scratch if it is unreadable or was made by another version of the app.

#### Scenario: First search
- **WHEN** the user searches a Bible whose index is not built
- **THEN** the screen shows that the index is being built, with progress, the rest of the app stays usable, and the search runs by itself when the index is ready

#### Scenario: After import
- **WHEN** the user imports a Bible
- **THEN** its index is built in the background and a later search is immediate

#### Scenario: Module replaced
- **WHEN** a Bible is imported over an installed one with the same id
- **THEN** the old index is not used and a new one is built

#### Scenario: Quit while building
- **WHEN** the app is closed while an index is being built
- **THEN** no half-built index is used at the next start, and it is built again

#### Scenario: Build fails
- **WHEN** an index cannot be built
- **THEN** one message says why and stays, and the build is tried again when the user presses Enter

#### Scenario: Damaged index
- **WHEN** the index files are unreadable
- **THEN** the index is built again and the user sees progress, not an error

### Requirement: Choosing the Bible
The app SHALL let the user choose which installed Bible to search, start on the Bible being read, and say for each whether it has Strong's data and whether its index is ready.

#### Scenario: Default Bible
- **WHEN** the user opens Search from the Reader's Search button
- **THEN** the Bible being read is chosen

#### Scenario: Index not ready
- **WHEN** a Bible's index is still being built
- **THEN** it can be chosen and is marked as building
