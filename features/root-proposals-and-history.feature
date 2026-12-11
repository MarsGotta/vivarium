Feature: Proposals waiting on a root and who confirmed it

  Scenario: pending-1 The root shows what the AI proposed for it (R5)
    Given the chat proposed a change to a field of the root and nobody decided it
    Then the root card shows it marked up in that field with "Aceptar" and "Rechazar"

  Scenario: pending-2 Accepting there is accepting in the chat
    When the author presses "Aceptar" on the root
    Then the field takes the text, the chat card reads accepted and one decision is logged

  Scenario: pending-3 Rejecting changes no file
    When the author presses "Rechazar"
    Then the root file keeps its bytes and the card disappears

  Scenario: pending-4 A fact from an unpublished part says it will be a draft
    Given the part the proposal comes from is not published
    Then the strip says "quedará como borrador"

  Scenario: pending-5 A close proposal on the root's text shows too
    Given the close of a part proposed a change to the root's text
    Then the root card offers to accept or reject it

  Scenario: history-1 The history says when the author confirmed it (R6)
    Given the author accepted a proposal on the root
    Then the history says "Verificada por ti el" and the day

  Scenario: history-2 A hand edit does not confirm
    When the author edits a field by hand
    Then no verified mark is written and the line is absent
