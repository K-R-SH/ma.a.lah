# passages Specification

## Purpose
Represent a set of verses from one versification, built from written references, with predictable set operations.

## Requirements

### Requirement: Building from references
The library SHALL build a passage from references containing several ranges, and overlapping or adjacent ranges MUST merge so the passage is normalised.

#### Scenario: Several ranges
- **WHEN** the reference `John 3:16-18; Rom 1` is parsed
- **THEN** the passage holds John 3:16 to 18 and all verses of Romans 1

#### Scenario: Overlap
- **WHEN** a reference contains overlapping ranges
- **THEN** each verse appears once

### Requirement: Set operations
The library SHALL provide union, intersection and difference of passages from the same versification, and results MUST match Java JSword on the recorded test cases.

#### Scenario: Difference
- **WHEN** one passage is subtracted from another
- **THEN** the result contains exactly the verses of the first that are not in the second

#### Scenario: Different versifications
- **WHEN** a set operation is attempted on passages of different systems
- **THEN** it fails with an error unless one passage is mapped first

### Requirement: Ordered iteration
Iterating a passage SHALL yield its verses in canonical order, once each.

#### Scenario: Order
- **WHEN** a passage built from `Rom 1; John 3` is iterated
- **THEN** John 3 verses come before Romans 1 verses

### Requirement: Printing
A passage SHALL print as the shortest reference text that parses back to an equal passage.

#### Scenario: Round trip
- **WHEN** any passage is printed and parsed again
- **THEN** the result equals the original passage

### Requirement: Empty passage
An empty passage SHALL be valid, SHALL iterate to nothing, and SHALL print as empty text.

#### Scenario: No verses
- **WHEN** two disjoint passages are intersected
- **THEN** the result is an empty passage and no error is raised
