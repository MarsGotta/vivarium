Feature: The practice guide
  The practice guide and the practice log are documents of the author space, outside any work. They open from the foot
  of the navigator, are written as plain Markdown and saved as the author pauses, and going back returns to the same
  work, branch and text. The line that says what the author practises now is the first paragraph under «Ahora».

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And «Parte (II)» of chapter 5 is open

  Rule: The foot of the navigator opens the guide

    @brief:practice-guide @id:practice-guide-1
    Scenario: «Guía de práctica» sits between «Tu voz» and «Ajustes»
      Then the foot of the navigator, under the name of the author space, lists «Tu voz», «Guía de práctica» and «Ajustes» in that order

    @brief:practice-guide @id:practice-guide-2
    Scenario: With no guide, the screen offers to create it from the kit's starting text
      When the author opens «Guía de práctica»
      Then the screen says there is no guide yet and offers «Crear la guía»
      When the author presses it
      Then «practice/narrative-guide.md» exists in the space with the kit's starting text, and the screen shows it to edit

    @brief:practice-guide @id:practice-guide-3
    Scenario: What the author writes is saved as they pause, over the bytes it was read from
      Given the guide exists
      When the author writes «Subtexto en el diálogo.» under «Ahora» and pauses
      Then the file holds exactly that text, and the front matter it had is untouched
      And the engine reads «Subtexto en el diálogo.» as what the author practises now

    @brief:practice-guide @id:practice-guide-4
    Scenario: Going back returns to the same work, branch and text
      Given the author typed a sentence in «Parte (II)»
      When the author opens the guide and goes back
      Then «Parte (II)» is open with the same text, and the sentence is saved

    @brief:practice-guide @id:practice-guide-5
    Scenario: The log opens from the guide once it exists
      Given the practice log exists
      When the author opens the guide
      Then the screen offers «Abrir la bitácora de práctica», and it opens the log as a document the same way

  Rule: One page of the author space stands in the window at a time, and the library leaves none over it

    @brief:space-navigation @id:practice-guide-6
    Scenario: From the guide, «Tu voz» takes its place, and «Biblioteca» leads to the library
      Given the author opened «Guía de práctica» from the foot of the navigator
      When the author chooses «Tu voz» in the same menu
      Then the voice stands in the centre and the guide is gone
      When the author chooses «Biblioteca»
      Then the library is shown, with the lateral of the work gone and no page of the author space over it

    @brief:space-navigation @id:practice-guide-7
    Scenario: Leaving the guide for the library saves what was just typed
      Given the guide exists and is open
      When the author types « Antes de irme.» at its end and chooses «Biblioteca» at once
      Then the library is shown with no page over it, and the guide's file holds « Antes de irme.»
