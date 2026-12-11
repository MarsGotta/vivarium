Feature: Fix a malformed root

  Scenario: malformed-1 Choose the missing type (R4)
    Given a root in the Characters folder has no type
    When the author chooses "Elegir el tipo" and picks Personaje
    Then the header gains the type and every other byte stays the same
    And the root enters the navigator, the map and the metrics

  Scenario: malformed-2 Open the file in the author's editor
    When the author chooses "Abrir el archivo"
    Then the file opens in the program the Mac assigns and Vivarium writes nothing

  Scenario: malformed-3 An unreadable header only offers the editor
    Given the header's YAML cannot be read
    Then only "Abrir el archivo" is offered and no type can be chosen

  Scenario: malformed-4 Match the malformed root artboard
    Then the alert matches its light and dark artboards
