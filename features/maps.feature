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

  @assumed
  Rule: A node moved on the map stays where the author put it, as her own choice kept under ".vivarium/", and «Reordenar» lets the links place every node again

    Scenario: maps-11 Move a node and have it stay
      Given the general map is open
      When the author holds Option and drags a node somewhere else (the node menu says so), and then reopens the map
      Then the node is drawn where she put it, and every other node is where the links put it
      And ".vivarium/map-pins.json" holds the point under the root's id and the root's own file is byte-identical
      When the author presses «Reordenar»
      Then every node is where the links put it and the file holds no point
      And a plain drag of a node onto another still asks for the words of a line, and «Alrededor de» keeps its rings
