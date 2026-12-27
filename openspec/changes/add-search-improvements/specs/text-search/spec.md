## MODIFIED Requirements

### Requirement: Exact words
By default the app SHALL match whole words only, case-insensitively, and MUST NOT drop common words; it MUST NOT stem words unless the person has turned on other word forms for that Bible. The only operators are those of Words mode search syntax; in Phrase mode all text is words.

#### Scenario: No stemming
- **WHEN** other word forms is off and the user searches `love` in Words mode
- **THEN** a verse that has only `loved` or `loves` is not listed

#### Scenario: Common words
- **WHEN** the user searches the phrase `to be`
- **THEN** verses containing that sequence are listed

#### Scenario: Operators in Phrase mode
- **WHEN** the user searches `faith OR hope` in Phrase mode
- **THEN** only verses with those three words in that order are listed

### Requirement: Choosing the Bible
The app SHALL let the user choose one or more installed Bibles to search, start with the versions open in Parallel, or the Bible being read when only one is, and say for each whether it has Strong's data and whether its index is ready. At least one Bible MUST stay chosen.

#### Scenario: Default Bible
- **WHEN** the user opens Search while one Bible is being read
- **THEN** that Bible is chosen

#### Scenario: Default from Parallel
- **WHEN** the user opens Search while KJV and WEB are shown in Parallel
- **THEN** both are chosen

#### Scenario: Changing the choice
- **WHEN** the user adds or removes a Bible in "Search in"
- **THEN** the search runs again over the chosen Bibles, starting at page 1

#### Scenario: Index not ready
- **WHEN** a Bible's index is still being built
- **THEN** it can be chosen and is marked as building

## ADDED Requirements

### Requirement: Words mode search syntax
In Words mode the app SHALL read `"quoted words"` as a phrase, `-item` as exclusion, `*` as any run of letters, and `OR` in capitals as either side, with `OR` binding tighter than the space between items. A query it cannot read MUST show a message naming the problem, keep the previous results and run no search.

#### Scenario: Phrase and word
- **WHEN** the user searches `"born again" water`
- **THEN** listed verses contain `born again` in that order and also `water`

#### Scenario: Exclusion
- **WHEN** the user searches `love -world`
- **THEN** no listed verse contains `world`

#### Scenario: Either word
- **WHEN** the user searches `faith OR hope love`
- **THEN** every listed verse contains `love` and at least one of `faith` and `hope`

#### Scenario: Wildcard
- **WHEN** the user searches `lov*`
- **THEN** verses with `love`, `loved` and `loveth` are listed and each such word is marked

#### Scenario: Hyphenated word
- **WHEN** the user searches `well-being`
- **THEN** nothing is excluded

#### Scenario: Only exclusions
- **WHEN** the user searches `-world`
- **THEN** a message asks for a word to look for

### Requirement: Other word forms
The app SHALL offer, for a Bible in a language it can stem, a switch that makes plain words in Words mode match other forms of the word, off by default and remembered for each Bible. Quoted words, wildcards, Phrase mode and Strong's numbers MUST stay exact.

#### Scenario: Switch on
- **WHEN** the switch is on for an English Bible and the user searches `love`
- **THEN** verses with `loves` or `loved` are listed too, and those words are marked

#### Scenario: Language without a stemmer
- **WHEN** only a Hebrew or ancient Greek Bible is chosen
- **THEN** the switch is not shown

### Requirement: Several Bibles
The app SHALL search all the chosen Bibles at once, however many, list each verse once with the marked text of every Bible that matched, and treat verses with different numbering as the same verse when the versification mapping says so. A verse matches only when one Bible's text satisfies the whole query.

#### Scenario: More than one page
- **WHEN** more than 25 verses match across the chosen Bibles
- **THEN** 25 rows are shown a page, with the same page controls as a search of one Bible

#### Scenario: Two matches in one verse
- **WHEN** John 3:16 matches in two chosen Bibles
- **THEN** it is one row with both texts, each naming its Bible, and the count counts it once

#### Scenario: Different numbering
- **WHEN** a psalm verse is numbered differently in the two Bibles
- **THEN** it is one row and each text shows its own reference

#### Scenario: Words split across Bibles
- **WHEN** one Bible's verse has only `loved` and another's only `world`, and the user searches `loved world`
- **THEN** the verse is not listed

#### Scenario: One index not ready
- **WHEN** one chosen Bible is still being indexed
- **THEN** results of the others are shown with a note naming it, and the search re-runs when it is ready

### Requirement: Sort order
The app SHALL list results in Bible order by default and SHALL offer Relevance for a Words or Phrase search in one Bible. With several Bibles the choice MUST be disabled with the reason.

#### Scenario: Relevance
- **WHEN** the user chooses Relevance
- **THEN** the same verses are listed, best match first, starting at page 1

#### Scenario: Several Bibles
- **WHEN** two Bibles are chosen
- **THEN** results are in Bible order and Relevance cannot be chosen

### Requirement: Book groups
The scope menu SHALL offer Pentateuch, History, Wisdom and poetry, Prophets, Gospels and Acts, Paul's letters, and Other letters and Revelation.

#### Scenario: A group
- **WHEN** the user chooses Gospels and Acts
- **THEN** only verses of Matthew to Acts are listed

#### Scenario: Group the Bible lacks
- **WHEN** the chosen Bible has only the New Testament
- **THEN** the Old Testament groups cannot be chosen
