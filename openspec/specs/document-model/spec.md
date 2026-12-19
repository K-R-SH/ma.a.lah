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
