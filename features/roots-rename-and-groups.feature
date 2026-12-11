Feature: Rename and group roots

  Scenario: rename-1 Keep a root's former name (E25)
    Given the root "Rose" exists
    When the author confirms renaming it to "Clara Whitfield"
    Then its title is "Clara Whitfield"
    And "Rose" is recorded in x-vivarium-former-names

  Scenario: rename-2 Review each former name in context (E25)
    Given the manuscript still says "Rose"
    When the author renames the root to "Clara Whitfield"
    Then each appearance of "Rose" is marked as a continuity comment
    And every manuscript byte stays the same

  Scenario: rename-3 Keep inbound links valid
    Given another concept links to the root
    When the author renames it and moves it into a group
    Then each inbound link still reaches the root or an OKF deprecated stub that points to it

  Scenario: rename-4 Group a root within its type (E52)
    When the author creates "High school" within Characters and drops Theo into it
    Then Theo appears under "High school" and remains a Character

  Scenario: rename-5 Persist groups in the work
    Given the author has created groups within Characters and moved Theo into one
    When the author reopens the work
    Then the groups and their contents are read from subfolders of that type
    And empty groups remain available

  Scenario: rename-6 Preserve the author's files through the store
    When the author renames a root, creates a group and moves a root into it
    Then every write to the author space goes through the store
    And only the metadata that the actions change is edited in existing concepts
    And the rename and group controls match the artboards in light and dark
