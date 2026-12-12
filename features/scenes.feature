Feature: Text by scenes

  Background:
    Given a prepared author space at "fixtures/tidewater-space" that holds "vivarium.yml" at its root
    And the work "tidewater" has the part "part-2.md" of level part, which the author opens

  @assumed
  Rule: A scene is the stretch between two scene breaks, kept by a marker comment on the line after its break that carries its id and the author's data about it, owner decision of 2026-12-12 (the builder picks the marker after the byte-stability tests)

    @brief:scenes @id:scenes-1
    Scenario: The marker is invisible in Markdown readers and keeps every byte through the editor
      Given part 2 holds two scenes, the second opened by "* * *" and "<!-- scene: bbb222 -->"
      When the author opens part 2, types a word in a paragraph of the first scene and waits for the save
      Then the file differs from the original by that word and by no other byte
      And the editor shows each scene break as a divider and no marker text

    @brief:scenes @id:scenes-2
    Scenario: A part written before scenes is read as scenes without writing anything
      Given part 2 holds a "* * *" break and no marker
      When the author opens the work
      Then the navigator can list two scenes of part 2 and no file has changed

    @brief:scenes @id:scenes-3
    Scenario: The first reference gives every scene an id and adds only markers
      Given part 2 holds two unmarked scenes
      When the author says what the second scene is
      Then both scenes have an id in the file and no word of the author's text changed

  @assumed
  Rule: The author starts a scene from "Nueva escena" and joins it to the previous one from the scene's popover; the earlier scene keeps its id and data

    @brief:scenes @id:scenes-4
    Scenario: A new scene starts after the paragraph where the cursor is
      Given part 2 holds one scene
      When the author puts the cursor in a paragraph and chooses "Nueva escena"
      Then the file gets "* * *" and a marker after that paragraph, and the editor shows a second scene

    @brief:scenes @id:scenes-5
    Scenario: Joining two scenes removes the break and the marker of the later one
      Given part 2 holds two marked scenes
      When the author opens the data of the second scene and chooses "Unir con la anterior"
      Then the file holds one scene with the first marker and all the prose

  @assumed
  Rule: The data of a scene (when it happens, where, who is present, its kind) is stored in its marker; the timeline and knowledge checks read it later

    @brief:scenes @id:scenes-6
    Scenario: The data survives edits and reopening
      Given the author saved the place "El muelle" and the kind "conversation" for the second scene
      When the author edits the prose and reopens the work
      Then the scene keeps its id and its data

  @assumed
  Rule: Published and exported text carries no marker, and the AI reads scenes through list_scenes and read_scene

    @brief:scenes @id:scenes-7
    Scenario: Copy for publishing strips the markers
      Given part 2 holds two marked scenes
      When the author copies the part for publishing
      Then the copy holds the break and no marker

    @brief:scenes @id:scenes-8
    Scenario: The agents list and read scenes
      Given part 2 holds two marked scenes
      When an agent calls list_scenes and read_scene
      Then it receives each scene's id, data and text, and a branch outside the work is refused
