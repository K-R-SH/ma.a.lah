# verse-vocabulary Specification

## Purpose

The words of one verse with their counts, and the verses related to it.

## Requirements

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
- **THEN** its verse numbers offer no word list, and related verses by meaning only

### Requirement: Verses related by vocabulary
The app SHALL list up to 50 other verses of the same Bible that match the verse's numbers found in fewer than 200 verses at least twice, most relevant first. A number the verse has twice counts twice.

#### Scenario: Related verses
- **WHEN** the user chooses "Vocabulary" among a verse's related verses
- **THEN** the results are listed under a heading naming the verse, without the verse itself

#### Scenario: Only common words
- **WHEN** every number of the verse is in 200 or more verses, or no other verse matches twice
- **THEN** the screen says there is nothing to show

### Requirement: Verses related by meaning
The app SHALL offer, before the vocabulary list, the verses that the built-in similarity list gives for a verse, in Bible order, without the verse itself.

#### Scenario: Meaning
- **WHEN** the user chooses "Related verses" for John 3:16
- **THEN** the "Meaning" list is shown, with verses such as John 3:17 and 1 John 4:9, and "Vocabulary" can be chosen

#### Scenario: Other numbering
- **WHEN** the Bible numbers verses differently from the list
- **THEN** the verse asked about and the verses shown are those of the Bible's own numbering

#### Scenario: Verse not in the list
- **WHEN** the list has nothing for a verse
- **THEN** the screen says so and still offers "Vocabulary"
