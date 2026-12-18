# Spec Delta

## ADDED Requirements

### Requirement: GBF parsing
The library SHALL parse GBF text into the same document tree as OSIS, reading its tag syntax without an XML parser, and MUST keep GBF tags it does not model as unknown nodes.

#### Scenario: Word with Strong's number in GBF
- **WHEN** a GBF verse has a word followed by a Strong's number tag
- **THEN** the tree holds a word node with that Strong's number
