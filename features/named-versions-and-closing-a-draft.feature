Feature: Name a version, and close the cycle of a part that is still a draft
  The author can keep the branch as it is under a name of their own, and ask for the close of a cycle on a part that is
  not published yet. Neither changes a word of the text.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository with no uncommitted changes
    And «Parte (II)» of chapter 5, a draft, is open

  Rule: «Guardar versión con nombre…» records the branch as it is saved, with the name the author chose

    @brief:named-versions @id:named-version-1
    Scenario: The cycle menu offers it with its shortcut and asks for the name
      When the author opens «Más acciones del ciclo»
      Then the menu offers «Guardar versión con nombre…» with «⌥⌘S», after «Cerrar ciclo…»
      When the author chooses it
      Then a question asks for the name, with «Versión de Parte (II)» ready in the field

    @brief:named-versions @id:named-version-2
    Scenario: The version is in the space's history with the name, and the Versions tab lists it as named
      Given the author types «Antes del cambio del muelle» and presses «Guardar versión»
      Then the space's history has one more version, called «Versión con nombre: Antes del cambio del muelle»
      And the Versions tab lists «Antes del cambio del muelle» with «con nombre» and the file is the same bytes as before

    @brief:named-versions @id:named-version-3
    Scenario: ⌥⌘S asks for the name from anywhere in the work
      When the author presses ⌥⌘S
      Then the same question opens

    @brief:named-versions @id:named-version-4
    Scenario: A name that is already used is not used twice, and a space that keeps no versions offers nothing
      Given the branch already has a version named «Final»
      When the author asks to name another «final»
      Then the question stays open and says there is a version with that name
      But in a space that keeps no versions, the menu does not offer «Guardar versión con nombre…»

  Rule: The cycle of a draft part can be closed

    @brief:close-draft @id:close-draft-1
    Scenario: «Cerrar ciclo…» is offered for a draft part and the close says it is a draft
      When the author opens «Más acciones del ciclo» on a part that is not published
      Then «Cerrar ciclo…» is there
      When the author chooses it
      Then the close opens, and where it says when a part was published it says «Parte (II) · borrador»
      And no file changes by opening it
