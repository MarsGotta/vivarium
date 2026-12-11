Feature: An accepted proposal can be taken back while the file is as the acceptance left it

  Owner decision of 2026-12-11: every feature the design canvas draws belongs to the first version.
  EstadosEditor draws «Propuesta aplicada en Las cartas · Deshacer» and MenusEscribir the card after the decision.

  @undo-1
  Scenario: Accepting a proposal says so, and offers to take it back (E31, glossary «Propuesta aplicada»)
    Given a chat or close proposal on a root, the plan or where we are
    When the author accepts it
    Then the file changes through the store and the engine keeps what it held before under .vivarium/proposals/undo/
    And a passing notice says «Propuesta aplicada en» the target, with «Deshacer»
    And the card says «Aceptada · la raíz cambió y el mapa se recalculó» with «Deshacer», and a rejected one says «Rechazada · ningún archivo cambió»
    And while the author edits the proposal the accepting button reads «Aceptar editada»

  @undo-2
  Scenario: Deshacer puts the file back only if it holds exactly what the acceptance wrote (E31)
    Given an accepted proposal whose file was not touched since
    When the author chooses «Deshacer»
    Then the file holds what it held before the acceptance, written through the store
    And the log gets an entry of its own, «undoProposal», and the accept entry stays as it was
    And the card is open again

  @undo-3
  Scenario: A file that changed since is left alone (E16)
    Given an accepted proposal whose file the author or another program changed since
    When the author chooses «Deshacer»
    Then nothing is written, and a calm message says the document changed since and offers the versions

  @undo-4 @assumed
  Scenario: A proposal opened again after an undo has a new revision id, so its second acceptance is logged
    Given the author took back an accepted proposal with the id «p»
    Then the card is open under the id «p~2», and under «p~3» after a second undo
    And accepting it again appends its own accept entry to the decision log, since the log keeps one entry for each id

  @voicepending-3
  Scenario: The alert says how often the author accepted the same kind of change (P14)
    Given the decision log holds the author's decisions on voice comments of that chapter that touch the proposal's quote or cut
    Then the alert says «Lo aceptaste N de M veces en el capítulo X», counted from the log and the comments' labels
    And when there are none the alert says nothing about it
