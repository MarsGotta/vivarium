Feature: Flat stretches and the author's own crutch words
  The craft metrics show, without any score, where a part's sentences run flat and how often the words the author
  chose to watch appear (P13). Both are plain counts in the engine; no model reads the text.

  @craft-flat-1
  Scenario: Seven or more consecutive sentences of similar length are a flat stretch
    Given a published part holds eight consecutive sentences within two words of their median length
    When the author opens Métricas › Oficio
    Then the card «Tramos planos» names the part and the paragraphs the stretch spans
    And the part's row notes «Un tramo plano al principio»
    And pressing the part's name opens it at that paragraph

  @craft-flat-2
  Scenario: A part without a flat stretch says nothing alarming
    Given no part has seven similar sentences in a row
    When the author opens Métricas › Oficio
    Then the card «Tramos planos» says «Nada destacable.»

  @craft-crutch-1
  Scenario: The author adds and removes the words and phrases to watch
    Given no crutch word is chosen yet
    When the author presses «Cambiar» on «Tus muletillas», adds «todavía» and «de repente» and presses «Listo»
    Then the card lists «todavía», «de repente»
    And `.vivarium/space.json` keeps them under craft.crutchWords, in the author's order, in a version
    And removing one takes it from the card and from the file

  @craft-crutch-2
  Scenario: Crutch words are counted whole, without caring for accents or capitals, in every part and in Comprobar
    Given a part writes «Todavía», «todavia» and «de repente» and the author watches both
    When the author opens Métricas › Oficio and presses «Comprobar» in the part
    Then the row's «Lo que más repites» starts with the watched words and their counts
    And «Se repite» in Comprobar starts with the same words and counts
    And a word inside a longer word is not counted
