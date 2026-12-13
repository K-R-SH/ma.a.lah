# Spec Delta

## Purpose
Keep the installed module library tidy and current.

## ADDED Requirements

### Requirement: Uninstall a module
The app SHALL remove an installed module and its search indexes when the user asks.

#### Scenario: Remove a module
- **WHEN** the user uninstalls a module
- **THEN** it disappears from the library and its index files are deleted

### Requirement: Update a module
The app SHALL tell the user when a repository offers a newer version of an installed module, and SHALL replace the old version when the user accepts.

#### Scenario: Newer version available
- **WHEN** a repository lists a newer version of an installed module
- **THEN** the library marks the update, and accepting it replaces the module and rebuilds its index
