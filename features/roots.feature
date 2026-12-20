Feature: Browse and edit a work's roots

  Roots are OKF concepts whose types and templates come from the work's kit.
  Every save goes through the store and changes only the bytes the author edited.

  Scenario: roots-1 Browse and search roots
    Given Tidewater has roots of several types
    When the author opens the Roots tab
    Then the roots are listed by name under their types in kit order
    And typing in the search filters by name and alias

  Scenario: roots-2 Open a root
    When the author opens a root from the navigator
    Then its card shows the type, name, aliases, status and the fields for its type
    And its free text appears below

  Scenario: roots-3 Save free text and fields
    When the author edits free text or a field and pauses for two seconds
    Then the store saves the edit to that root
    And every other byte, including unknown and extension keys, stays the same

  Scenario: roots-4 Create a root by hand (E24)
    When the author chooses a type from the Roots add menu and names the new root
    Then it opens with that type's template
    And its OKF file is in that type's folder with draft status and today's human authorship

  Scenario: roots-5 Add an alias
    When the author adds an alias to a root
    Then the alias is added to x-vivarium-alias
    And no other bytes change

  Scenario: roots-6 Open unreadable front matter
    Given a root with unreadable front matter
    Then the navigator marks it
    And opening it shows a read-only view without rewriting the file

  Scenario: roots-7 Match the artboards
    Then the Roots tab, root card and new-root step match the artboards in light and dark
    And controls and sections for later changes stay out of the screen

  # The author's decision of 20 December 2026: the narrative kit gains the root types Grupo and Motivo. Kits are data: poetry has its own Motivo and no Grupo.
  Scenario: roots-8 The narrative kit has the root types Grupo and Motivo
    Given a work of the narrative kit
    When the author opens the new-root step and the navigator
    Then the types «Grupo» and «Motivo» are offered like the others, each with its icon and its folder («groups/», «motifs/»)
    And a work of the poetry kit has «Motivo» and no «Grupo»
    And a root brought in with «vivarium.tipo: grupo» or «motivo» is a Group or a Motif root, with its text untouched

  @assumed
  Rule: Notes the bring-in kept in "archive/" whose type is one the work's kit has now (it lacked it when the folder was converted) are one proposal in Salud, and accepting brings them into the roots in one step; the wording and the place are assumed

    Scenario: roots-9 The archive's notes become roots when the kit has their type
      Given a work whose "archive/" holds notes with "type: Grupo" and "type: Motivo", and a root archived on purpose under "archive/roots/"
      When the author opens Salud
      Then one row says «2 notas del archivo son grupos o motivos. ¿Traerlas a Raíces?», and «Ver» lists their titles, each with its header as it would be saved, raw
      When she presses «Traer a Raíces»
      Then each note is in the kit's folder for its type («roots/groups/», «roots/motifs/»), every byte as it was except the value of «type», which becomes the kit's own name, in one version she can go back to from Versiones
      And a note whose file name is taken in the roots stays in the archive and is said, and the rest moved
      When the author presses «Ahora no» instead
      Then the row goes and nothing moves, and it comes back only when the archive changes
      And no path comes from a title, an absolute path, «..» or a link is never followed, and an archived root under "archive/roots/" is not offered
