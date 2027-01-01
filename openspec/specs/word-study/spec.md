# word-study Specification

## Purpose

Let a reader see the original-language data behind a word.

## Requirements

### Requirement: Opening word study
The app SHALL open word study when Study marks are on and the user taps a word that has a Strong's number or a morphology code, or chooses it with the keyboard, and SHALL mark the chosen word in the text. With Study marks off no word is interactive. A word with no study data MUST NOT be interactive, and the panel MUST NOT open empty. Opening and closing the panel MUST NOT move the reading position.

#### Scenario: Tap a word with data
- **WHEN** the user taps a word that has a Strong's number
- **THEN** the panel opens with that word's data and the word is marked in the text

#### Scenario: Study marks off
- **WHEN** Study marks are off and the user taps a word that has data
- **THEN** nothing opens, and the text stays clean

#### Scenario: Study marks switched off while the panel is open
- **WHEN** the user turns Study marks off with the panel open
- **THEN** the panel closes and the word is no longer marked

#### Scenario: Word without data
- **WHEN** the user taps a word that has no Strong's number and no morphology code
- **THEN** nothing opens and the panel, if open, stays on its word

#### Scenario: Bible without word data
- **WHEN** the open Bible has no study data at all
- **THEN** no word in it is interactive

#### Scenario: Keyboard
- **WHEN** the user moves into the chapter text with Tab, moves between words that have data with the left and right arrows, and presses Enter
- **THEN** the panel opens for the focused word, and Escape closes it and returns focus to that word

#### Scenario: Close
- **WHEN** the user closes the panel
- **THEN** the word is no longer marked and the text is where it was

### Requirement: Strong's number and headword
The panel SHALL show the tapped word as written, every Strong's number the word carries (as `G509` or `H430`, without leading zeros whichever form the module uses), and the headword and transliteration of the chosen number, and MUST show the lexicon entry of the first number at once, as STEP does. When a word carries several numbers, the user MUST be able to choose between them, on a tab for each that shows its transliteration and number. When a word carries several numbers, a KJV verb code (`strongMorph:`) MUST be shown only with a number that the Hebrew Bible has as a verb.

#### Scenario: Word with data
- **WHEN** the user taps a Greek word tagged G509
- **THEN** the panel shows "G509", the Greek headword, its transliteration and the entry's meaning

#### Scenario: Several numbers
- **WHEN** the tapped word carries two Strong's numbers
- **THEN** both are shown as choices, the first is chosen, and choosing the second shows its entry

#### Scenario: Verb tagged with the object marker
- **WHEN** the tapped word carries H853, H1254 and the code `strongMorph:TH8804`
- **THEN** the tab for H853 shows no morphology, and the tab for H1254 does

#### Scenario: Padded numbers
- **WHEN** a module tags a word `H07225` and another tags it `H7225`
- **THEN** both show "H7225" and the same entry

#### Scenario: Hebrew headword
- **WHEN** the entry has no headword in Hebrew letters (StrongsHebrew has only a transliteration)
- **THEN** the panel shows the Hebrew or Aramaic word from the Open Scriptures Hebrew Lexicon as the headword, with the transliteration beside it, and the source line credits it

### Requirement: Same number in the text
While the panel is open, the app SHALL mark the other words, in every pane, that carry one of the chosen word's numbers, as STEP does. The Greek article (G3588) SHALL mark nothing. Any other number STEP treats as too common to mark (such as `and` and the Hebrew object marker) SHALL mark only the words that begin with it, and only when the chosen word begins with it. After the user goes to a number an entry mentions, its words are marked instead.

#### Scenario: Words with the same number
- **WHEN** the user taps a word tagged G509 in a chapter that tags another word `G0509`
- **THEN** the tapped word is marked as selected and the other is filled in the same yellow, and closing the panel clears both

#### Scenario: Word with two numbers
- **WHEN** the user taps a word tagged H853 and H1254
- **THEN** words tagged H1254 and words that begin with H853 are marked

### Requirement: Similar words
While the panel is open, the app SHALL fill in green, unlike the yellow of the same number, the words whose number STEP's lexicon lists as related to one of the chosen word's numbers, without STEP's stop words.

#### Scenario: Related number
- **WHEN** the user taps a word tagged G25 and the chapter has a word tagged G26
- **THEN** the word tagged G26 is filled in green

### Requirement: Bible without data is explained
Where nothing on show has word data in the chapter, the app SHALL dim Study marks and SHALL say why when they are pressed, without changing the saved setting.

#### Scenario: No data
- **WHEN** no version on show has a Strong's number or a morphology code in the chapter, and the user presses Study marks
- **THEN** a message names the versions and says they have no word data here

### Requirement: Outside morphology lookup
For a Greek word without a morphology code the Lexicon tab SHALL offer "Lookup morphologies", which opens Perseus in the system's browser and says that it needs internet. The app MUST NOT load it in its own window.

#### Scenario: Greek word without a code
- **WHEN** the tapped word has a Greek number and no code
- **THEN** the link is offered, for the word as written in a Greek text and otherwise for the entry's headword

### Requirement: Lexicon entry
The app SHALL show the lexicon entry for the chosen Strong's number from the installed lexicon of that language (or, when that one lacks the number, from another that has it, Strong's first), as meaning, the part of the definition after `:--` as the renderings the source lists, and the etymology clause as "from G507" with a link. The parts MUST together contain all the text of the source entry and nothing else, so that nothing is dropped, added or reworded.

#### Scenario: Open an entry
- **WHEN** the user opens the entry for a Strong's number
- **THEN** the etymology, meaning and renderings shown, put back together, equal the source lexicon's entry with its markup removed and its line wraps collapsed

#### Scenario: Entry without a `:--` part or an etymology clause
- **WHEN** an entry has no `:--` or its first clause names no Strong's number
- **THEN** the whole text is shown as the meaning

#### Scenario: Linked numbers
- **WHEN** the entry's etymology clause or a "see GREEK for 25" line names a Strong's number
- **THEN** the number is a link that shows that entry in the same panel, and a number the lexicon has no entry for is shown as plain text. The "see" lines are shown as one list of numbers, without the repeated words

#### Scenario: No lexicon for the language
- **WHEN** no installed lexicon covers the number's language (the user removed it from disk by hand, or the file cannot be read)
- **THEN** the panel says which lexicon is missing and points to the Library, and the Morphology tab still works

#### Scenario: Source named
- **WHEN** an entry is shown
- **THEN** the panel names the lexicon module it came from

### Requirement: Readable morphology
The app SHALL expand each morphology code of the word into labelled rows (part of speech and, for each field the code has, tense, voice, mood, person, case, number, gender and the like) and one sentence in plain English, using STEP's tables for Greek (Robinson codes, with or without the `robinson:` or `sb:` prefix) and for Hebrew (the codes of the Open Scriptures morphology, prefixes joined by `/`). Text MUST be English in this change.

#### Scenario: Verb code
- **WHEN** the user opens the Morphology tab of a word whose code is `V-IAI-3S`
- **THEN** the rows say Verb, Imperfect, Active, Indicative, 3rd, Singular, and a sentence says what the code means in plain words

#### Scenario: Hebrew code with a prefix
- **WHEN** the word's code is `HTd/Ncmpa`
- **THEN** each of the two parts is expanded in turn, and the parts are labelled as the prefix and the word

#### Scenario: Hebrew part that STEP's table lacks
- **WHEN** STEP's table lacks a part of a Hebrew code and the Open Scriptures morphology describes it
- **THEN** the part shows its part of speech and details from Open Scriptures, without a sentence, and the source line names Open Scriptures

#### Scenario: Code not in the tables
- **WHEN** the word's morphology code is not in the app's tables
- **THEN** the raw code is shown with a note that it cannot be expanded, nothing is guessed, and the rest of the panel works

#### Scenario: Several codes
- **WHEN** the word carries more than one morphology code
- **THEN** each is expanded under its own heading with its code

#### Scenario: Word with a number but no code
- **WHEN** the word has a Strong's number and no morphology code
- **THEN** there is no Morphology tab

#### Scenario: KJV verb number
- **WHEN** the word's code is `strongMorph:TH8804`
- **THEN** the rows say Verb, Qal, Perfect, and the source line names Open Scriptures

#### Scenario: Source named
- **WHEN** morphology is shown
- **THEN** the panel names whose table it comes from and its licence (STEP Bible, and Open Scriptures when it filled a part)

### Requirement: Search from the panel
The panel SHALL offer "Search G509" for the chosen number, and the verse count of that number in the open Bible once its search index exists. Both depend on `add-search`: until it is built, neither is shown.

#### Scenario: Search the number
- **WHEN** the user presses "Search G509"
- **THEN** the Search screen opens on the Strong's number tab with G509, in the Bible being read

#### Scenario: Verse count
- **WHEN** the open Bible's index exists
- **THEN** the panel shows how many verses contain the number, named "In the New Testament", "In the Old Testament" or "In this Bible" by where they are

### Requirement: Panel layout
The panel SHALL be docked to the bottom of the text, in the column of the text and not over the sidebar, in every window width and in both Single and Parallel. It MUST NOT dim or hold the text: the text above it stays readable and scrolls on its own, and the dock is as wide as the text column. It MUST be taller or shorter at the person's choice (a drag on its grip, or the arrow keys, Home and End on the grip), with the height kept for the next start. It MUST be in two columns (the word and its chips on the left, the tabs and rows on the right) from 960 px wide, and in one column below that. Opening it or changing its height MUST NOT scroll the text, except that a tapped word the dock would hide is moved to just above it. It MUST be usable with the keyboard alone and by screen reader, and focus MUST move into it when it is opened with the keyboard and stay in the text when it is opened with a mouse or a touch.

#### Scenario: Narrow window
- **WHEN** the window is 600 px wide and the user taps a word
- **THEN** the same content opens in one column under the text, with no dimming, and closing it returns to the text

#### Scenario: Taller dock
- **WHEN** the user drags the grip of the dock upwards, or presses the Up arrow on it
- **THEN** the dock becomes taller, stays within limits (at least 180 px, at most 70% of the window) and has the same height when it is opened again

#### Scenario: Screen reader
- **WHEN** the panel opens or its content changes
- **THEN** the panel is a labelled region and the changed headword is announced politely

### Requirement: Lexicon picker
The word panel SHALL let the user choose, separately for Greek and Hebrew, between STEP Bible and each installed lexicon keyed by Strong's numbers, and SHALL remember the choice.

#### Scenario: Choose Strong's
- **WHEN** the user picks Strong's Greek and opens another Greek word
- **THEN** the entry is from Strong's Greek

#### Scenario: Chosen lexicon removed
- **WHEN** the chosen module is removed
- **THEN** STEP Bible's entry is shown

#### Scenario: Linked entry
- **WHEN** the chosen lexicon files a number as a link to a headword
- **THEN** the headword's entry is shown

### Requirement: Verse references in an entry
A verse reference in a definition SHALL be a link that shows that verse in the Bible being read.

#### Scenario: Follow a reference
- **WHEN** the user chooses "Mat.5.43" in an entry
- **THEN** the text shows Matthew 5:43 and the panel stays open

### Requirement: Verses tab
The word panel SHALL have a Verses tab that lists the verses with the chosen number in the Bible the word was tapped in.

#### Scenario: Open a verse from the list
- **WHEN** the user chooses a verse in the tab
- **THEN** the text shows that verse and the panel stays open
