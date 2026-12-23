# app-shell Specification

## Purpose

Give the app one window with a way to move between its screens, a theme, and a short help page.

## Requirements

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

### Requirement: Narrow windows
When the window is narrower than 640 px the navigation SHALL become a tab bar at the bottom with the same items, as in the design's phone boards, and the shell MUST NOT scroll sideways at 360 px wide. The chapter circle that sits above the tab bar belongs to `add-reading-and-navigation`.

#### Scenario: Narrow window
- **WHEN** the window is 360 px wide
- **THEN** the navigation is a tab bar at the bottom and the page has no horizontal scrollbar

### Requirement: Theme
The app SHALL offer a light and a dark theme, and a System choice that follows the operating system's setting, and MUST apply a change of theme without a restart.

#### Scenario: System follows the operating system
- **WHEN** the theme is System and the operating system switches to dark
- **THEN** the app shows its dark theme

### Requirement: Reduced motion
The app MUST NOT animate movement when the operating system asks for reduced motion.

#### Scenario: Reduced motion requested
- **WHEN** the operating system asks for reduced motion
- **THEN** screen changes and panels appear without movement

### Requirement: Help page
The app SHALL include a help page, opened from a Help card on the Settings screen, that works offline, has a table of contents, and covers reading, going to a passage, comparing versions, adding a Bible, and settings. It MUST NOT need a network connection.

#### Scenario: Offline help
- **WHEN** the device has no network and the user opens Help
- **THEN** the help page is shown in full
