Feature: Browse and edit a work's roots

  Roots are OKF concepts whose types and templates come from the work's kit.
  Every save goes through the store and changes only the bytes the author edited.

  Scenario: roots-1 Browse and search roots
    Given Tidewater has roots of several types
    When the author opens the Roots tab
    Then the roots are listed by name under their types in kit order
    And typing in the search filters by name and alias

  Scenario: roots-2 Open a root
    When the author opens a root from the navigator
    Then its card shows the type, name, aliases, status and the fields for its type
    And its free text appears below

  Scenario: roots-3 Save free text and fields
    When the author edits free text or a field and pauses for two seconds
    Then the store saves the edit to that root
    And every other byte, including unknown and extension keys, stays the same

  Scenario: roots-4 Create a root by hand (E24)
    When the author chooses a type from the Roots add menu and names the new root
    Then it opens with that type's template
    And its OKF file is in that type's folder with draft status and today's human authorship

  Scenario: roots-5 Add an alias
    When the author adds an alias to a root
    Then the alias is added to x-vivarium-alias
    And no other bytes change

  Scenario: roots-6 Open unreadable front matter
    Given a root with unreadable front matter
    Then the navigator marks it
    And opening it shows a read-only view without rewriting the file

  Scenario: roots-7 Match the artboards
    Then the Roots tab, root card and new-root step match the artboards in light and dark
    And controls and sections for later changes stay out of the screen
