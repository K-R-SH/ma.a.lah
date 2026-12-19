# Spec Delta

## ADDED Requirements

### Requirement: TEI lexicon entries
The library SHALL parse the TEI markup of lexicon entries into the document tree, keeping the entry's headword, Strong's references and text, and MUST keep unmodelled TEI elements as unknown nodes.

#### Scenario: Strong's entry
- **WHEN** an entry of a TEI lexicon such as StrongsGreek is parsed
- **THEN** the tree holds the entry's text and its references to other entries

#### Scenario: Unmodelled TEI element
- **WHEN** an entry contains a TEI element with no dedicated node type
- **THEN** the tree contains an unknown node with that element's name, attributes and children
