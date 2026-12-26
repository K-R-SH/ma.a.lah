## ADDED Requirements

### Requirement: Headings switch
With headings off, the app SHALL leave out headings that are not part of the Bible's text, and MUST keep canonical titles (STEP, `default.xsl`: `@canonical = 'true' or $Headings = 'true'`).

#### Scenario: Section heading
- **WHEN** headings are off and a chapter has a section heading
- **THEN** the heading is not shown and no verse text is lost

#### Scenario: Psalm title
- **WHEN** headings are off and a psalm's title is marked canonical
- **THEN** the title is shown

### Requirement: Verses on separate lines
With this switch on, each verse SHALL start on a new line, and the paragraphs and poetry the module marks SHALL stay.

#### Scenario: Paragraph of several verses
- **WHEN** the switch is on and three verses share a paragraph
- **THEN** each of the three starts on its own line

### Requirement: Version reference
With this switch on, each verse SHALL start with its full reference and version, such as `John 3:16 KJV`, in place of the bare number.

#### Scenario: Verse numbers off
- **WHEN** version reference is on and verse numbers are off
- **THEN** each verse starts with its reference and version

#### Scenario: Parallel
- **WHEN** version reference is on beside another version
- **THEN** each cell names its own version

### Requirement: Dyslexia-friendly font
With this option on, the app SHALL draw English text in OpenDyslexic without a network connection, and MUST leave Greek and Hebrew text in their own fonts.

#### Scenario: Hebrew beside English
- **WHEN** the option is on and OSHB is shown beside the KJV
- **THEN** the English text is in OpenDyslexic and the Hebrew text is unchanged
