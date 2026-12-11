Feature: Map the roots of a work

  Scenario: maps-1 See labeled relationships across the work (E26)
    Given Nora and Theo have a relationship labeled "allies"
    When the author opens the general map
    Then Nora and Theo are root nodes joined by a line labeled "allies"

  Scenario: maps-2 See the roots that appear in a chapter (E27)
    When the author opens a chapter map
    Then it shows only the roots mentioned in that chapter
    And it shows relationships between those roots

  Scenario: maps-3 See knowledge as of the selected chapter (E28)
    Given Iris has always known a secret and Nora learns it in part (3 I)
    When the author opens the map of chapter 2
    Then Iris appears among the roots that know the secret and Nora does not
    When the author opens the map of chapter 3
    Then Nora appears among the roots that know the secret

  Scenario: maps-4 Open a root from its node
    When the author activates a root node on the map
    Then the existing root view opens for that root

  Scenario: maps-5 Use the maps without writing author files
    When the author opens the general map and browses chapter maps
    Then the author's files are byte-identical

  Scenario: maps-6 Match the map artboards
    Then the general and chapter maps match their light and dark artboards
