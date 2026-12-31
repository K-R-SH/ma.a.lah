# parallel-view Specification

## Purpose

Compare translations by showing several Bibles side by side.

## Requirements

### Requirement: Side by side versions
In the Normal view the app SHALL show two or more installed Bibles for the same place side by side, up to six when the window is wide enough, with verses level across them. The window width MUST NOT limit the number of versions in the other views.

#### Scenario: Two versions
- **WHEN** the user adds a second version to the view
- **THEN** both versions show the same chapter next to each other

#### Scenario: Six versions
- **WHEN** six versions are added in a window wide enough for them
- **THEN** all six are shown, and adding a seventh is not offered

#### Scenario: Narrow window
- **WHEN** the window is too narrow for another pane at the minimum width of 280 px
- **THEN** adding a version is disabled in the Normal view, and an info button beside it says why

### Requirement: Resizable panes
The app SHALL let the user change the width of the panes by dragging or with the keyboard, and each pane MUST keep a minimum width.

#### Scenario: Resize
- **WHEN** the user drags the handle between two panes, or focuses it and presses an arrow key
- **THEN** the panes change width and neither goes below the minimum

### Requirement: Verse alignment across numbering systems
Verses SHALL line up across versions even when the versions use different versification, using the verse mapping, and no text MAY be dropped.

#### Scenario: Different numbering
- **WHEN** two versions number a psalm differently
- **THEN** corresponding verses are shown side by side, and verses with no counterpart show as empty

#### Scenario: Merged and split verses
- **WHEN** one version has one verse where the other has two
- **THEN** the single verse spans both rows, and its verse numbers are shown

#### Scenario: Extra verse
- **WHEN** one version has a verse (such as a psalm title counted as a verse) that the first version does not have
- **THEN** it is shown in an extra row next to the verse it belongs with

### Requirement: Scroll together
The panes SHALL scroll as one, so that a verse stays level with its counterparts.

#### Scenario: Scrolling
- **WHEN** the user scrolls the chapter
- **THEN** every pane moves together

### Requirement: Manage the versions
The app SHALL let the user add, remove and change the versions shown, keep the place when doing so, and remember the choice for the next run. Removing down to one version returns to the Reader.

#### Scenario: Remove a version
- **WHEN** the user removes one of three versions
- **THEN** the other two stay, in their order, at the same place

#### Scenario: Back to one
- **WHEN** the user removes the second of two versions
- **THEN** the Reader shows the first version

### Requirement: Versions that lack the book
A pane whose version has no text for the book SHALL say so and the other panes MUST still show.

#### Scenario: Missing book
- **WHEN** one of three versions has no text for the book being read
- **THEN** its pane shows a message naming the book, and the other two show the chapter

### Requirement: Direction per pane
Each pane SHALL use the direction and language of its version.

#### Scenario: Hebrew beside English
- **WHEN** a Hebrew Bible is shown beside an English one
- **THEN** the Hebrew pane reads right to left and the English pane left to right
