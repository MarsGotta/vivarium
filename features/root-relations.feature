Feature: Relate two roots

  Scenario: relations-1 Create a labelled relation from the root menu (E26)
    Given the work has the characters Nora Vance and Theo
    When the author opens "Nueva relación desde Theo…", picks Nora Vance, types the label "aliados" and creates it
    Then a relationship root between them holds the label "aliados"
    And the general map shows a line between Nora Vance and Theo labelled "aliados"

  Scenario: relations-2 Create a relation from a node of the map
    When the author opens the menu of a node and chooses "Nueva relación desde aquí…"
    Then the dialog opens with that root already chosen in «Entre»
    And creating it keeps the author on the map

  Scenario: relations-3 Refuse a root related to itself
    When the author chooses the same root on both sides
    Then "Crear relación" stays disabled
    And no file is written

  Scenario: relations-4 A pair has one relationship
    Given Nora Vance and Iris already have a relationship
    When the author creates a relation between them in either order
    Then that relationship opens and no file is written

  Scenario: relations-5 A root with no relation offers to add one
    Given Theo has no relation and no link
    When the author shows only his relations on the map
    Then the map says he has none and offers "Añadir una relación"

  Scenario: relations-6 Match the relation artboards
    Then the dialog and the root menu match their light and dark artboards
