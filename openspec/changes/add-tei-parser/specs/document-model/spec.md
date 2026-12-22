# Spec Delta

## ADDED Requirements

### Requirement: TEI lexicon entries
The library SHALL parse the TEI markup of a lexicon entry into the document tree, with typed nodes for the entry, its headwords (`orth`, with their `type` and `rend`), its pronunciation and its definition, and MUST keep every other TEI element as an unknown node with its name, attributes and children. The tree of an entry MUST match the structure of what Java JSword's OSIS filter makes of the same entry for the recorded test entries.

#### Scenario: Strong's entry
- **WHEN** an entry of a TEI lexicon such as StrongsGreek is read as a document
- **THEN** the tree holds the headword, the transliteration, the pronunciation and the definition text, in the order of the entry

#### Scenario: Unmodelled TEI element
- **WHEN** an entry contains a TEI element with no dedicated node type
- **THEN** the tree contains an unknown node with that element's name, attributes and children

#### Scenario: Closing tag with no opening tag
- **WHEN** an entry contains a closing tag that was never opened, as every StrongsGreek entry does with `</entryFree>`
- **THEN** the entry is still read, the stray tag is dropped as JSword does, and the document carries a warning

### Requirement: Plain-text lexicon entries
The library SHALL read an entry of a lexicon whose source type is plain text as a document of text, one text node per line with line breaks between them, so that a blank line can be told from a wrapped line, and MUST NOT read `<` or `&` in such text as markup.

#### Scenario: StrongsHebrew entry
- **WHEN** an entry of StrongsHebrew is read as a document
- **THEN** the first line holds the number, the transliteration and the pronunciation, and the definition follows after a blank line

#### Scenario: Angle bracket in plain text
- **WHEN** a plain-text entry contains `<` in its text
- **THEN** it appears in the tree as text
