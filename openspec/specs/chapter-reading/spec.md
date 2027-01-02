# chapter-reading Specification

## Purpose

Show a chapter from an installed Bible, offline, with the formatting the module carries.

## Requirements

### Requirement: Show a chapter
The app SHALL show any chapter of an installed Bible with correct text and verse numbers, read from the module without loading the whole module.

#### Scenario: Open a chapter
- **WHEN** the user opens John 3 in an installed Bible
- **THEN** the chapter text and its verse numbers are shown and match the module's content

#### Scenario: Book introduction
- **WHEN** a module has an introduction for a book and the user opens chapter 1 of that book
- **THEN** a closed control above chapter 1 is named for the introduction, and opening it shows the introduction, so that verse 1 is in view before then

### Requirement: Structure and formatting
The app SHALL show headings, notes, poetry lines and indentation, paragraphs, words of Jesus and divine names as the module marks them, including paragraphs and poetry that start in one verse and end in another. The output MUST follow the rendering rules recorded from STEP's stylesheet, and the structure shown MUST be the structure the module marks. It MUST be reviewed against screenshots of STEP, run locally, for the test passages, module by module.

#### Scenario: Poetry the module marks
- **WHEN** a psalm is shown from a module that marks its poetry lines
- **THEN** the lines and their indentation are shown as the module marks them

#### Scenario: Poetry the module does not mark
- **WHEN** the same psalm is shown from a module that carries no line markup
- **THEN** the text flows as one paragraph, and the app does not invent line breaks

#### Scenario: Paragraph across verses
- **WHEN** a paragraph begins in one verse and ends in a later verse
- **THEN** it is shown as one paragraph

#### Scenario: Unknown markup
- **WHEN** a verse contains markup the app does not model
- **THEN** its text is still shown and nothing is dropped

### Requirement: Notes
The app SHALL show a marker for each note in the text, and opening a marker SHALL show the note's text under its verse.

#### Scenario: Open a note
- **WHEN** the user activates a note marker with the mouse or the keyboard
- **THEN** the note text appears under the verse, and activating the marker again hides it

### Requirement: Reading options
The app SHALL apply the reading settings to the chapter: text size, red letters, verse numbers and Study marks.

#### Scenario: Red letters off
- **WHEN** red letters are off
- **THEN** words of Jesus are shown in the normal text colour

#### Scenario: Study marks
- **WHEN** Study marks are on
- **THEN** each word that has Strong's data has a line below it, and with Study marks off the text is clean

#### Scenario: Word tap before word study
- **WHEN** the user taps a word
- **THEN** word study opens for that word if Study marks are on and the word has study data (see the `word-study` capability), and nothing else changes in the chapter

### Requirement: Previous and next chapter
The app SHALL offer the previous and the next chapter, across book boundaries, with buttons at the top and the end of the chapter and with the keyboard.

#### Scenario: End of a book
- **WHEN** the user goes to the next chapter from the last chapter of Matthew
- **THEN** Mark 1 is shown

#### Scenario: Ends of the Bible
- **WHEN** the first chapter of Genesis or the last chapter of Revelation is shown
- **THEN** there is no previous chapter, or no next chapter, and its button is disabled

### Requirement: Text direction and language
The app SHALL show a chapter in the direction and language of its module.

#### Scenario: Hebrew
- **WHEN** a Hebrew Bible chapter is shown
- **THEN** it is shown right to left with the Hebrew language set

### Requirement: Chapters that cannot be shown
The app SHALL say so, in words, when a chapter cannot be shown, and MUST NOT show an empty page without a reason.

#### Scenario: Book without text
- **WHEN** the user opens a book for which the module has no text
- **THEN** a message says the version has no text for that book

#### Scenario: Module that cannot be read
- **WHEN** an installed Bible is in a format the app cannot read, or needs a key
- **THEN** a message names the module and says why it cannot be shown

### Requirement: Remember the place
The app SHALL reopen at the last place and version of the previous run.

#### Scenario: Restart
- **WHEN** the user closes the app at Romans 8 and opens it again
- **THEN** Romans 8 is shown in the same version

#### Scenario: Version removed
- **WHEN** the remembered version has been removed
- **THEN** the first installed Bible is used at the same place

### Requirement: Works offline
Reading SHALL NOT need a network connection once modules are installed.

#### Scenario: No network
- **WHEN** the device has no network
- **THEN** all installed Bibles open and display normally

### Requirement: Fast chapter display
A chapter SHOULD appear within 100 milliseconds of the request once the module is open, and opening a module MUST NOT load the whole module into memory.

#### Scenario: Large module
- **WHEN** a large module is opened and a chapter requested
- **THEN** the chapter appears within the target time and memory use stays well below the module's size

### Requirement: Accessible reading
The chapter SHALL be readable with a keyboard and a screen reader: headings are real headings, note markers are buttons with a name, and the verse that was navigated to is announced.

#### Scenario: Keyboard
- **WHEN** the user tabs through a chapter
- **THEN** every note marker can be reached and opened, and the focus is visible

### Requirement: Version reference
With the Version reference switch on, each line of the interleaved view SHALL name its version and the full reference in that version's own numbering (STEP, `XVRef`: `(ESV: John 3:16)`). The switch MUST NOT change the other views.

#### Scenario: Interleaved
- **WHEN** the switch is on and the KJV and ASV are interleaved at John 3:16
- **THEN** the lines name "(KJV: John 3:16)" and "(ASV: John 3:16)"

#### Scenario: Different numbering
- **WHEN** a version numbers the verse differently from the first
- **THEN** its line names its own chapter and verse

#### Scenario: Columns
- **WHEN** the switch is on and the versions are in columns
- **THEN** the columns look as they do with the switch off

### Requirement: Headings switch
With headings off, the app SHALL leave out headings that are not part of the Bible's text, and MUST keep canonical titles (STEP, `default.xsl`: `@canonical = 'true' or $Headings = 'true'`).

#### Scenario: Section heading
- **WHEN** headings are off and a chapter has a section heading
- **THEN** the heading is not shown and no verse text is lost

#### Scenario: Psalm title
- **WHEN** headings are off and a psalm's title is marked canonical
- **THEN** the title is shown

### Requirement: Verses on separate lines
With this switch on, each verse SHALL start on a new line, and the paragraphs and poetry the module marks SHALL stay.

#### Scenario: Paragraph of several verses
- **WHEN** the switch is on and three verses share a paragraph
- **THEN** each of the three starts on its own line

### Requirement: Dyslexia-friendly font
With this option on, the app SHALL draw English text in OpenDyslexic without a network connection, and MUST leave Greek and Hebrew text in their own fonts.

#### Scenario: Hebrew beside English
- **WHEN** the option is on and OSHB is shown beside the KJV
- **THEN** the English text is in OpenDyslexic and the Hebrew text is unchanged
