Feature: What a root knows in each chapter, and the chapter picker

  Scenario: knowledge-1 List what a root knows chapter by chapter (R7, E28)
    Given Nora learns a secret in chapter 5
    When the author chooses "Qué sabe en cada capítulo" on her node
    Then chapter 4 says she does not know it and chapter 5 says she does

  Scenario: knowledge-2 A draft source is marked
    Given she learns it in a part that is not published
    Then the row says "borrador"

  Scenario: knowledge-3 A row opens its map
    When the author chooses a chapter in the list
    Then the map of that chapter opens

  Scenario: knowledge-4 A secret lists who knows it
    When the author asks the same of a secret
    Then each chapter lists who knows it and who does not yet

  Scenario: picker-1 Chapters are grouped under their episode (R8)
    When the author opens the chapter picker of a chapter map
    Then the chapters sit under their episode and the current one is checked

  Scenario: picker-2 Draft and empty chapters say so
    Then a chapter with an unpublished part says "borrador"
    And a chapter without mentions says "vacío" and cannot be chosen

  Scenario: picker-3 Older episodes fold into a range
    Then earlier episodes show one row "Capítulo 1 a 5…" that opens in place

  Scenario: picker-4 Match the picker artboard
    Then the picker matches its light and dark artboards
