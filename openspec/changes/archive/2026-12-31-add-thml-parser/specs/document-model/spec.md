# Spec Delta

## ADDED Requirements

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
