Feature: Names that look like roots but are not
  Comprobar tells the author, without a model, about capitalised words that look like the name of a root and are not
  one (P10, E19: an undeclared nickname does not count). The author decides each one; nothing changes by itself.

  @unknown-names-1
  Scenario: A nickname that abbreviates a root's name gets a card
    Given the open part writes «—Me quedo, Ris.» and the work has the root «Iris Calloway»
    When the author presses «Comprobar»
    Then the first phase shows a card «« Ris » parece el nombre de una raíz, pero no lo es.»
    And the card offers «Alias de Iris», «Nueva raíz» and «Ignorar»
    And the card matches the Comprobar artboard in light and dark

  @unknown-names-2
  Scenario: «Alias de Iris» adds the alias through the store and the card leaves
    Given the card of «Ris» is shown
    When the author presses «Alias de Iris»
    Then the root file gains the alias «Ris» in its front matter and no other byte changes
    And the card leaves and the word counts as a mention of Iris

  @unknown-names-3
  Scenario: «Ignorar» keeps the card away for this work
    Given the card of «Ris» is shown
    When the author presses «Ignorar»
    Then the card leaves, the work keeps the name in its ignored file, and a new check shows no card

  @unknown-names-4
  Scenario: «Nueva raíz» opens the new-root form with the word as its name
    Given the card of «Ris» is shown
    When the author presses «Nueva raíz» and chooses a type
    Then the new-root form opens with that type and «Ris» as its name

  @unknown-names-5
  Scenario: Nothing to say, no card
    Given the open part names only declared roots and ordinary words
    When the author presses «Comprobar»
    Then no card about names is shown
