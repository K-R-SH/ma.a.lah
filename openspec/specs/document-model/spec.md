# document-model Specification

## Purpose
Turn the raw OSIS text of a verse into a typed tree that keeps all meaning needed to display and study it.

## Requirements

### Requirement: OSIS parsing
The library SHALL parse the raw OSIS text of a verse into a document tree, and the tree MUST match the structure of Java JSword's normalised OSIS for the recorded test verses.

#### Scenario: Plain verse
- **WHEN** a verse with only text is parsed
- **THEN** the tree holds one text node with that text

#### Scenario: Recorded verses
- **WHEN** the recorded test verses are parsed
- **THEN** each tree is structurally equal to the recorded Java structure

### Requirement: Fragment tolerance
The parser SHALL accept verse text that is a fragment of a larger document, with unclosed or stray elements, and MUST NOT fail the whole verse because of one malformed element.

#### Scenario: Unclosed element
- **WHEN** a verse contains an element that is opened and never closed
- **THEN** a tree is still returned, and the problem is recorded as a warning

### Requirement: Word annotations
The tree SHALL keep a word's Strong's numbers, lemma and morphology codes on its word node.

#### Scenario: Word with Strong's number
- **WHEN** a word element carries a Strong's number and morphology code
- **THEN** the word node holds both values

### Requirement: Unknown content preserved
Elements the parser does not model SHALL be kept as unknown nodes with their name, attributes and children, and MUST NOT be dropped.

#### Scenario: Unmodelled element
- **WHEN** a verse contains an element with no dedicated node type
- **THEN** the tree contains an unknown node with that element's name, attributes and children

### Requirement: Structure nodes
The tree SHALL represent verse boundaries, paragraphs, poetry lines, headings, notes, cross-references, quotations (including words of Jesus), divine names, emphasis, translation-change markup and variants.

#### Scenario: Poetry
- **WHEN** a verse contains indented poetry lines
- **THEN** the tree holds line nodes with their indentation

### Requirement: Serialisation
The tree SHALL serialise to JSON and read back to an equal tree.

#### Scenario: Round trip
- **WHEN** a tree is serialised and read back
- **THEN** the result equals the original tree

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

### Requirement: Plain-text verses

The library SHALL read a verse of a module whose source type is plain text, or that names none, as a document of text with line breaks between lines, and MUST NOT read `<` or `&` in it as markup. ThML and GBF verses MUST be refused until they have parsers.

#### Scenario: Plain-text Bible

- **WHEN** a chapter is opened in a Bible whose source type is `Plaintext`
- **THEN** its verses are shown as text

### Requirement: ThML parsing
The library SHALL parse ThML text from commentary modules into the same document tree as OSIS, turning scripture references into reference nodes, and MUST NOT fail a whole entry because of one malformed element.

#### Scenario: Scripture reference in a commentary
- **WHEN** a ThML entry contains a scripture reference element
- **THEN** the tree holds a reference node whose target is that verse or range

#### Scenario: Reference relative to the entry
- **WHEN** the entry of Genesis 1:14 holds a reference written `8:22; 9:13`
- **THEN** the targets are Genesis 8:22 and Genesis 9:13

#### Scenario: Malformed ThML
- **WHEN** an entry has an element that is never closed, or text that looks like a tag and is not one
- **THEN** a tree is still returned with its references, and the problem is recorded as a warning
