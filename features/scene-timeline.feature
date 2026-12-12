Feature: The story's time by scene

  Background:
    Given a prepared author space at "fixtures/tidewater-space" that holds "vivarium.yml" at its root
    And the work "tidewater" has parts with scenes, each with the data its marker holds (when, where, who is present)

  @assumed
  Rule: A scene's time is what the author wrote in its marker, read as a calendar date (2026-11-15 20:30, 15/11/2026) or in the kit's words for story time; a time that cannot be read is left out, never guessed, owner decision of 2026-12-12

    @brief:scene-timeline @id:scene-timeline-1
    Scenario: A scene told after another that happens before it is a warning with its quote, place and what to do
      Given part 2 tells a scene at 20:30 on the 16th and then one at 18:00 that says nothing of looking back
      When the author presses "Comprobar" in part 2
      Then Comprobar lists a "Cronología" card with the scene's first sentence, "Parte (II) · escena 2 · El puerto", what is wrong and what to do
      And no file of the work has changed

    @brief:scene-timeline @id:scene-timeline-2
    Scenario: A scene that says it looks back is not a warning
      Given the later-told scene has the kind "Recuerdo", or opens with a phrase the kit gives for looking back
      When the author presses "Comprobar"
      Then Comprobar lists no card about its time

    @brief:scene-timeline @id:scene-timeline-3
    Scenario: An opening that says the scene comes after the one before while its date does not is a warning
      Given a scene opens "Al día siguiente" and its date is before the previous scene's
      When the author presses "Comprobar"
      Then Comprobar lists a card that quotes that sentence and names the scene it is compared with

    @brief:scene-timeline @id:scene-timeline-4
    Scenario: A chapter outside the days its episode covers is a warning when the work says how many
      Given the work's index says an episode covers 7 days, and a scene of the chapter happens 14 days after the episode's first scene
      When the author presses "Comprobar"
      Then Comprobar lists one card for that chapter with the days the episode covers
      And an episode's own file may say where it starts, and a work that says nothing gets no such card

  @assumed
  Rule: Cronología draws the scenes in a lane under each part, with the events, and Comprobar's questions are marked there, owner decision of 2026-12-12

    @brief:scene-timeline @id:scene-timeline-5
    Scenario: The scenes sit under their parts with when and where, and a scene with a warning is marked
      When the author opens Cronología
      Then each part with scenes has a lane of scene chips with each one's date and place
      And a scene with a time warning has the mark and its accessible name says so
      And opening Cronología writes nothing

    @brief:scene-timeline @id:scene-timeline-6
    Scenario: The scene popover offers the places and the characters the scene names
      Given a scene's prose names El puerto and Nora and its data says neither
      When the author opens the scene's popover
      Then it offers "El puerto" as a place and "Nora Vance" among who appears, and choosing them fills the fields without writing
      And "Guardar" writes them into the scene's marker

  @assumed
  Rule: The agents read the scenes in story order with the same warnings, and the AI check proposes only what the deterministic checks cannot see, owner decision of 2026-12-12

    @brief:scene-timeline @id:scene-timeline-7
    Scenario: read_scene_checks and read_timeline give the scenes in story order and the warnings
      When an agent calls read_scene_checks and read_timeline
      Then it receives the scenes ordered by their times with each warning's quote, place and proposed fix
      And a branch or scene outside the work, a "../" or an absolute path, is refused

    @brief:scene-timeline @id:scene-timeline-8
    Scenario: The cards and the scene chips use the canvas's tokens in light and dark
      Then the card of Comprobar has the surface, border, radius, padding and type of the name card the canvas draws
      And the scene chip has the radius and type of the canvas's node chips, with every text at 4.5:1
