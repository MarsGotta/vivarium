Feature: Mark a root obsolete

  Scenario: obsolete-1 Retire a root without losing a word (R2)
    When the author chooses "Marcar como obsoleta…" on Theo and confirms
    Then the file keeps its text and records status deprecated and its previous status
    And the badge reads "Obsoleta" and the navigator strikes the name through

  Scenario: obsolete-2 An obsolete root is out of the map, the mentions and the metrics
    Given Theo is obsolete
    Then the map no longer shows him
    And his name is no longer underlined or counted as a mention

  Scenario: obsolete-3 Take it back
    Given Theo is obsolete
    When the author chooses "Volver a activar" or "Deshacer"
    Then the file is byte-identical to what it was before

  Scenario: obsolete-4 Say what replaces it
    When the author picks a replacement in «La sustituye»
    Then the file records superseded_by and opening it opens the replacement

  Scenario: obsolete-5 Match the obsolete controls
    Then the root menu and the dialog match their light and dark artboards
