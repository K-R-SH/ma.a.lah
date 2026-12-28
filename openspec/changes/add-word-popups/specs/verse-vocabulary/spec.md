## ADDED Requirements

### Requirement: Words of a verse
In a Bible with Strong's numbers, choosing a verse number SHALL list each distinct number of the verse once, in verse order, with its gloss, original form, and the number of verses that have it in the book and in the Bible.

#### Scenario: Open a verse
- **WHEN** the user chooses verse 16 of John 3 in a tagged Bible
- **THEN** its words are listed with both counts, and choosing a word opens the word panel

#### Scenario: Count opens a search
- **WHEN** the user chooses a word's book count
- **THEN** a Strong's search for that number in that book opens

#### Scenario: Index not ready
- **WHEN** the Bible's index is still building
- **THEN** the words are listed and the counts say they are not ready yet

#### Scenario: Untagged Bible
- **WHEN** the Bible has no Strong's numbers
- **THEN** its verse numbers offer no word list

### Requirement: Verses related by vocabulary
The app SHALL list up to 50 other verses of the same Bible that share the verse's numbers found in fewer than 200 verses, most relevant first.

#### Scenario: Related verses
- **WHEN** the user chooses "Related verses" for a verse
- **THEN** the results are listed under a heading naming the verse, without the verse itself

#### Scenario: Only common words
- **WHEN** every number of the verse is in 200 or more verses
- **THEN** the screen says there is nothing to compare by
