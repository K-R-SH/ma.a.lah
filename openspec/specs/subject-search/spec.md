# subject-search Specification

## Purpose

Find Nave's topics and the Bibles' own section headings that hold the words typed, and read their verses.

## Requirements

### Requirement: Topics by subject
The app SHALL find the topics of Nave's Topical Bible whose name or subheading contains all the typed words, matching English word forms, offline, and list them by topic with their subheadings. Reference behaviour: STEP's extended Nave search.

#### Scenario: Topic name
- **WHEN** the user searches the subject `Aaron`
- **THEN** the topic AARON is listed with its subheadings

#### Scenario: Subheading
- **WHEN** the typed word is only in a subheading
- **THEN** that topic is listed with the matching subheading

#### Scenario: Nothing found
- **WHEN** no topic or heading matches
- **THEN** the screen says so

### Requirement: Verses of a topic
The app SHALL show the verses of an opened subheading in the chosen Bibles, mapped from Nave's numbering, within the chosen scope, and open the Reader at a chosen verse.

#### Scenario: Open a subheading
- **WHEN** the user opens a subheading
- **THEN** its verses are shown with their text

#### Scenario: Verses the Bible lacks
- **WHEN** the chosen Bible has only the New Testament
- **THEN** subheadings with only Old Testament references are not listed

### Requirement: Headings
The app SHALL also list the section headings of the chosen Bibles that contain the typed words, with their verse.

#### Scenario: A heading
- **WHEN** a chosen Bible has a heading with the typed words
- **THEN** it is listed under that Bible's headings and opens at its verse

#### Scenario: Bible without headings
- **WHEN** no chosen Bible has headings
- **THEN** only topics are listed
