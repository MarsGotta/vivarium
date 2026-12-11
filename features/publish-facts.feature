Feature: The facts a part makes firm, told before publishing
  Marking a part as published turns the facts that came from it from draft to firm (E47). The dialog says which ones,
  in the words of the kit, and changes nothing by itself.

  @publish-facts-1
  Scenario: The dialog lists the facts that come from this part
    Given a root declares a character as knowing a secret since the part, and another root names the part as its source
    When the author opens «Marcar como publicada…»
    Then «Al marcarla» starts with «2 hechos que salen de esta parte pasan de borrador a firmes» and names both
    And the line matches the Publicar artboard in light and dark

  @publish-facts-2
  Scenario: A part with no facts shows no such line
    Given no root points to the part
    When the author opens «Marcar como publicada…»
    Then «Al marcarla» holds only the cycle-close line and the open comments

  @publish-facts-3
  Scenario: More than three facts name three and count the rest
    Given five facts come from the part
    When the author opens «Marcar como publicada…»
    Then the line says «5 hechos», names three and ends with «y 2 más»
