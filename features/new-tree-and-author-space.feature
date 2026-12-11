Feature: New tree and author space

  @space-1
  Scenario: Welcome and continue without AI (E01, E05)
    Given Vivarium opens for the first time with no saved connection
    Then Welcome explains that AI proposes, the author owns the Markdown, and there are no counters or streaks
    When the author continues without AI from Connections
    Then Vivarium asks where the works live

  @space-2
  Scenario: Choose an existing author folder (E07)
    Given the author has a folder with existing files
    When the author chooses the folder and opens it without starting versions
    Then the folder is shown as the author space
    And every existing file and directory entry stays unchanged

  @space-3
  Scenario: Create a folder and grant permission to keep versions (E07)
    Given the author chooses a location and name for a new author space
    Then Vivarium asks whether to keep versions
    When the author grants permission and creates the space
    Then Vivarium creates one git repository at the author space root
    And the Library shows that the space has no trees yet

  @space-4
  Scenario: Show the Library as it is on disk
    Given the Library has known trees and saved versions
    When the author returns to the Library after another program edits one tree and moves another
    Then the available tree is listed with its current details and an outside changes notice
    And the missing tree is shown with its last known folder

  @space-5
  Scenario: Choose the name, Kit and form of a tree (E08)
    Given the author starts a new tree from the Library
    When the author names it and chooses a form of Long-form narrative
    Then the chosen name, Kit and form carry into the next step
    And the space has no new work folder yet

  @space-6
  Scenario: Start a tree by conversing (E08)
    Given Claude is connected and the author has chosen the name, Kit and form
    When the author talks about the work
    Then the Zeed and proposed roots take shape alongside the conversation
    When the author accepts one proposed root, discards another and creates the tree
    Then the tree appears in the Library
    And its Zeed and accepted root are in the first version of the tree
    And the discarded root has no work document

  @space-7
  Scenario: Create a tree without AI (E09)
    Given the author has continued without AI
    When the author names a new tree and creates it without filling in the Zeed
    Then its folder contains a blank Zeed for the author to fill in by hand

  @space-8
  Scenario: Remember the selected space across launches
    Given the author has opened an author space
    When Vivarium restarts
    Then the Library opens in the chosen space
    When Vivarium starts with a different author space as a launch argument
    Then that launch opens the named space

  @space-9
  Scenario: Create and version through the store without overwriting existing files
    Given existing author files and a folder with the proposed tree's name
    When the author attempts to create that tree
    Then the store refuses the collision and preserves every existing byte
    When the author creates a tree with an unused name
    Then its files are saved through the store
    And its first version contains only the new tree files
