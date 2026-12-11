Feature: Suggestions, ignoring and new roots from a misspelt word
  The spelling menu of a marked word offers the Mac's own guesses and three actions that never touch the manuscript
  on their own. Every guess is the author's choice, taken from the offline system checker; no model is asked. This
  completes what the design canvas draws in «Menú de ortografía» (owner decision of 2026-12-11).

  @spelling-suggestions-1
  Scenario: The menu lists up to three guesses, the first in bold, above the actions
    Given the open part has a misspelt word the system checker has guesses for
    When the author opens the spelling menu of the marked word
    Then the guesses come first, at most three, the first one in bold, then a divider
    And «Añadir al diccionario propio», «Ignorar en este árbol» and «Crear raíz «word»…» follow
    And the menu matches the «Menú de ortografía» artboard in light and dark

  @spelling-suggestions-2
  Scenario: A word without guesses shows only the three actions
    Given the open part has a misspelt word the checker has no guess for
    When the author opens the spelling menu of the marked word
    Then the menu shows no guess and no divider, only the three actions

  @spelling-suggestions-3
  Scenario: Choosing a guess replaces the word as one undoable step, keeping its capital
    Given the author opens the spelling menu of a marked word
    When the author chooses a guess
    Then the word is replaced in the editor, with a capital when the word had one
    And one undo brings the misspelt word back
    And the file changes only through autosave, by the replaced bytes alone

  @spelling-ignore-1
  Scenario: «Ignorar en este árbol» leaves the word alone in this work only
    Given the open work has a misspelt word that appears twice
    When the author chooses «Ignorar en este árbol»
    Then every mark of the word disappears and the spelling count drops
    And the work keeps the word in `.vivarium/spelling-ignored.json`
    And the space dictionary is unchanged
    And after reopening the space the word is still not marked

  @spelling-create-root-1
  Scenario: «Crear raíz «word»…» asks for the type, then opens the new root's form named after the word
    Given the author opens the spelling menu of a marked word
    When the author chooses «Crear raíz «word»…» and then a root type
    Then the new-root form opens with the type chosen and the word as its name
    And nothing is written until the author confirms the form
    And after the root exists the word is no longer marked
