Feature: The check's third phase is a copy-editing pass

  Owner decision of 2026-12-11: every feature the design canvas draws belongs to the first version.
  Comprobar.dc.html draws "3 · Corrección" after the consistency pass.

  @copyedit-1
  Scenario: Copy-editing is the last phase of the check, and the author starts it (P10)
    Given a publishable part was checked and its consistency pass is done
    Then the panel shows "3 · Corrección" quietly, with "después" and "Puntuación fina y estilo, como comentarios de norma."
    And nothing leaves the computer until the author presses "Corregir ahora"
    When the author presses it
    Then the review runner starts with only the lens the kit gives the check, with the review task's model
    And the passages the fixed norm rules already report are given to the run to leave alone

  @copyedit-2
  Scenario: Its results are ordinary norm comments and change no prose (P8, P10)
    Given the copy-editing pass finished
    Then the panel says how many norm comments it made, or that it made none
    And each is a comment of the part labelled "norma" that the author accepts, rejects or answers as any other
    And no file of the author's text changed, and the "Norma N" badge counts them with the fixed rules' slips
    And without a connected AI the phase says it needs one, and at the usage limit it says it can be retried

  @copyedit-3
  Scenario: The review dialog leaves the norm lens to the check (P8, owner decision of 2026-12-11)
    When the author opens the review dialog
    Then Oficio, Voz, Tono and Continuidad are checked
    And the norm lens reads "Norma · se hace al comprobar" and is unchecked
    And a review started from the dialog uses only the checked lenses
