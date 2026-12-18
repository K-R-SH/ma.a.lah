# Spec Delta

## ADDED Requirements

### Requirement: ThML parsing
The library SHALL parse ThML text from commentary modules into the same document tree as OSIS, turning scripture references into reference nodes, and MUST NOT fail a whole entry because of one malformed element.

#### Scenario: Scripture reference in a commentary
- **WHEN** a ThML entry contains a scripture reference element
- **THEN** the tree holds a reference node whose target is that verse or range

#### Scenario: Malformed ThML
- **WHEN** an entry has an element that is never closed
- **THEN** a tree is still returned, and the problem is recorded as a warning
