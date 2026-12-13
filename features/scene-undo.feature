Feature: Undoing, redoing and removing a scene

  Background:
    Given a prepared author space at "fixtures/tidewater-space" that holds "vivarium.yml" at its root
    And the work "tidewater" has the part "part-2.md" of level part, which the author opens

  @assumed
  Rule: Cmd+Z and Cmd+Shift+Z undo and redo a scene the author started, and the file follows; owner decision of 2026-12-12

    @brief:scene-undo @id:scene-undo-1
    Scenario: A scene is taken back and put back
      Given the author started a scene with "Nueva escena"
      When the author presses Cmd+Z, and then Cmd+Shift+Z
      Then the break and the scene it started leave the file and come back

  @assumed
  Rule: "Nueva escena" and the "Cambio de escena" item of the slash menu start nothing when a scene break already follows the paragraph, and say nothing

    @brief:scene-undo @id:scene-undo-2
    Scenario: A second click writes no second break
      Given the author started a scene after a paragraph
      When the author chooses "Nueva escena" again with the cursor in that paragraph
      Then the file is as it was and no notice is shown

  @assumed
  Rule: A scene break is taken away with Backspace at the start of the paragraph after it, with Delete at the end of the paragraph before it, or with "Quitar cambio de escena" on the scene's tab; the scenes merge and keep the first scene's data

    @brief:scene-undo @id:scene-undo-3
    Scenario: Backspace removes the break, and a later scene's data goes to a first scene that had none
      Given part 2 holds two scenes, only the second with a place
      When the author presses Backspace at the start of the first paragraph of the second scene
      Then the break is gone, the first scene's marker holds the place, and the prose is whole

    @brief:scene-undo @id:scene-undo-4
    Scenario: Delete at the end of the paragraph before a break removes it
      Given part 2 holds two scenes
      When the author presses Delete at the end of the last paragraph of the first scene
      Then the break and the second marker are gone and the prose is whole

    @brief:scene-undo @id:scene-undo-5
    Scenario: The author is asked only when both scenes have data
      Given part 2 holds two scenes that both have a place
      When the author chooses "Quitar cambio de escena" on the second scene's tab
      Then a question asks to remove and join, nothing is written until the author says yes, and then the first scene's data is kept
