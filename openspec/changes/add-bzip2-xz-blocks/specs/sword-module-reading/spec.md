# Spec Delta

## ADDED Requirements

### Requirement: BZIP2 and XZ blocks
The library SHALL read zText, zCom and zLD modules whose blocks are compressed with BZIP2 or XZ, with output equal to Java JSword.

#### Scenario: BZIP2 module
- **WHEN** a module with BZIP2 blocks is read
- **THEN** every verse equals the one Java JSword reads

#### Scenario: XZ module
- **WHEN** a module with XZ blocks is read
- **THEN** every verse equals the one Java JSword reads
