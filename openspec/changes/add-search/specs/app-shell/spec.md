# Spec Delta

## MODIFIED Requirements

### Requirement: Screens and navigation
The app SHALL provide a navigation control with the items Read, Search, Library, Notes and bookmarks, and Settings, as in the UI design, and it MUST mark the open one. Notes and bookmarks SHALL be shown but unavailable until the change that builds it is done. The control MUST be reachable and usable with the keyboard alone.

#### Scenario: Open a screen
- **WHEN** the user chooses Library in the navigation
- **THEN** the Library screen is shown and Library is marked as the current screen

#### Scenario: Open Search
- **WHEN** the user chooses Search in the navigation
- **THEN** the Search screen is shown and Search is marked as the current screen

#### Scenario: Screen not built yet
- **WHEN** the user tries to open Notes and bookmarks before it is built
- **THEN** nothing opens, the item is marked unavailable to assistive technology, and the shell stays where it was

#### Scenario: Keyboard only
- **WHEN** the user moves through the navigation with Tab and Enter
- **THEN** every available screen can be opened and the focused item is visibly marked
