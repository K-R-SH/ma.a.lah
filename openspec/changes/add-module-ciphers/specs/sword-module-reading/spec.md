# Spec Delta

## ADDED Requirements

### Requirement: Deciphering with a key
The library SHALL read a module that needs a cipher key when the correct key is supplied, with output equal to the unlocked module, and MUST fail with a clear error, not return wrong text, when the key is wrong.

#### Scenario: Correct key
- **WHEN** an enciphered module is opened with its key
- **THEN** its verses read the same as the unlocked module

#### Scenario: Wrong key
- **WHEN** an enciphered module is opened with a wrong key
- **THEN** reading fails with an error that names the module
