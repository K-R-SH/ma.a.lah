# view-modes Specification

## Purpose

Lay versions out side by side or line by line, and mark how their words differ.

## Requirements

### Requirement: Choose a view
The app SHALL offer the Normal and Interleaved views from the Reader's top bar, MUST keep the place and the versions when the view changes, and MUST still show the chosen view after a restart.

#### Scenario: Change view
- **WHEN** the user shows the KJV and ASV at John 3 and picks Interleaved
- **THEN** the same chapter and versions are shown interleaved

#### Scenario: One version
- **WHEN** one version is shown and the user opens the View menu
- **THEN** Interleaved and Show differences are dimmed and say that they need another version

### Requirement: Interleaved view
The interleaved view SHALL show each verse of the chapter followed by that verse in each other version, mapped between numbering systems as in Parallel, and no text MAY be dropped. It MUST show all the chosen versions whatever the window width.

#### Scenario: Merged verse
- **WHEN** one version has one verse where the first has two
- **THEN** one group holds both verses of the first version and the single verse of the other

#### Scenario: Extra verse
- **WHEN** a version has a verse that the first version does not have
- **THEN** it is shown next to the verse it belongs with

#### Scenario: Narrow window
- **WHEN** four versions are chosen in a window that fits two columns
- **THEN** the interleaved view shows all four

#### Scenario: Words stay words
- **WHEN** Study marks are on and the user picks a tagged word in an interleaved line
- **THEN** the word study opens for it

### Requirement: Show differences
With Show differences on, the app SHALL mark, in every other version of the first version's language, the words that are not in the first version and the words of the first version that are missing, comparing whole words and ignoring case, accents, Hebrew points and punctuation. The text MUST otherwise stay as the module has it.

#### Scenario: Changed word
- **WHEN** the first version reads "saith unto him" and another reads "said unto him"
- **THEN** the other line shows "saith" struck through and "said" underlined, and "unto him" unmarked

#### Scenario: Only case and punctuation differ
- **WHEN** two verses differ only in capitals and commas
- **THEN** nothing is marked

#### Scenario: Another language
- **WHEN** a Greek Bible is shown beside two English ones
- **THEN** the English pair is compared, and the Greek text is unmarked and says it is not compared

#### Scenario: A reworded phrase reads as one
- **WHEN** one version says "upon the face of the deep" and the other "over the surface of the deep"
- **THEN** "upon the face" is marked missing and "over the surface" is marked added, with "the" inside them

#### Scenario: Nothing to compare
- **WHEN** no other version is in the first version's language
- **THEN** Show differences is dimmed and pressing it says why

#### Scenario: Same original word
- **WHEN** both versions tag their words and "everlasting" and "eternal" carry the same number
- **THEN** "eternal" has the faint mark and "everlasting" is not drawn in that line

#### Scenario: Numbers that cannot be trusted
- **WHEN** most identical words of the two versions carry different numbers
- **THEN** the numbers are ignored and every difference has the full mark

#### Scenario: Screen reader
- **WHEN** a screen reader reads a marked line
- **THEN** added and missing words are announced as inserted and deleted
