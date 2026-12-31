## MODIFIED Requirements

### Requirement: Side by side versions
In the Normal view the app SHALL show two or more installed Bibles for the same place side by side, up to six when the window is wide enough, with verses level across them. The window width MUST NOT limit the number of versions in the other views.

#### Scenario: Two versions
- **WHEN** the user adds a second version to the view
- **THEN** both versions show the same chapter next to each other

#### Scenario: Six versions
- **WHEN** six versions are added in a window wide enough for them
- **THEN** all six are shown, and adding a seventh is not offered

#### Scenario: Narrow window
- **WHEN** the window is too narrow for another pane at the minimum width of 280 px
- **THEN** adding a version is disabled in the Normal view, and an info button beside it says why
