# Spec Delta

## Purpose
Give the app one window with a way to move between its screens, a theme, and a short help page.

## ADDED Requirements

### Requirement: Screens and navigation
The app SHALL provide the screens Reader, Library, Settings and Help, and a navigation control that opens each of them and marks the open one. The control MUST be reachable and usable with the keyboard alone.

#### Scenario: Open a screen
- **WHEN** the user chooses Library in the navigation
- **THEN** the Library screen is shown and Library is marked as the current screen

#### Scenario: Keyboard only
- **WHEN** the user moves through the navigation with Tab and Enter
- **THEN** every screen can be opened and the focused item is visibly marked

### Requirement: Narrow windows
The navigation SHALL move to the bottom of the window when the window is narrower than 640 px, and the shell MUST NOT scroll sideways at 360 px wide.

#### Scenario: Narrow window
- **WHEN** the window is 360 px wide
- **THEN** the navigation is at the bottom and the page has no horizontal scrollbar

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
The app SHALL include a help page that works offline, has a table of contents, and covers reading, going to a passage, comparing versions, adding a Bible, and settings. It MUST NOT need a network connection.

#### Scenario: Offline help
- **WHEN** the device has no network and the user opens Help
- **THEN** the help page is shown in full
