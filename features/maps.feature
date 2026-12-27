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

  Rule: Pointing at a root shows it beside the map, and a click draws the map again around it (the author, 27 December)

    Scenario: maps-13 Read about a root without moving the map
      Given the map is open with the panel beside it
      When the author rests the pointer on Theo, or reaches his node with the keyboard
      Then the panel shows the detail of Theo and no node moves
      And the detail stays while the pointer goes to the panel, and crossing another root on the way does not change it
      And a line, a list or the words of a new line that the author opened in the panel stay until she closes them
      And with the panel folded, a card beside the node says it and the panel stays folded

    Scenario: maps-14 See what is around a root
      Given the map is open, in any of its views
      When the author clicks Theo
      Then the map is drawn again around Theo, and the panel shows his detail
      And a double click on Theo opens his root, whatever the new drawing put under the pointer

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
