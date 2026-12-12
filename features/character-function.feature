Feature: What each character moves, part by part

  Background:
    Given a prepared author space at "fixtures/tidewater-space" that holds "vivarium.yml" at its root
    And the work "tidewater" has the characters Iris and Nora, the arc "El deshielo", an outline that names the arc, and five parts that name both characters

  @assumed
  Rule: A part records what its characters move in its own front matter, as the author's data; an arc is a root of the kit's type Arco, and the thresholds are kit data with a default of 3, owner decision of 2026-12-12

    @brief:character-function @id:charfunc-1
    Scenario: The function of a part is a line for each character that moves something
      Given part 1 holds the lines "Iris > El deshielo: se atreve a pedir ayuda"
      When the engine reads the work
      Then Iris moves "El deshielo" in part 1 and Nora, who appears there, moves nothing
      And a part without the record is marked as not looked at, and says nothing about its characters

    @brief:character-function @id:charfunc-2
    Scenario: Reading writes nothing
      Given the work holds recorded parts
      When the strip, the checks or the agents read the function
      Then every file of the author's folder is byte-identical

  @assumed
  Rule: The close proposes what each present character moves and the author accepts or edits it; acceptance writes only the part's front matter through the store

    @brief:character-function @id:charfunc-3
    Scenario: The close proposes a function and accepting it keeps the prose byte-identical
      Given a part is published and its close proposes "Nora > El deshielo: le devuelve la llave"
      When the author accepts it
      Then the part's front matter holds the line and the part's prose is byte-identical
      And a line of the same character and arc replaces the earlier one
      And the decision is logged and the acceptance can be undone

    @brief:character-function @id:charfunc-4
    Scenario: The author edits a function before accepting it, or rejects it
      Given a function proposal is pending
      When the author edits its line and accepts, or rejects it
      Then the file holds the author's line, or no file changes

    @brief:character-function @id:charfunc-5
    Scenario: A character or an arc the work does not have, or an id that leaves the work, is refused
      When the close's agent proposes a character or arc that is not a root, or "../x" or an absolute path
      Then it is refused and leaves no card

  @assumed
  Rule: Deterministic warnings, in Comprobar and in Métricas, with the quote, the place and what to do

    @brief:character-function @id:charfunc-6
    Scenario: A character that appears in N parts in a row and moves nothing
      Given Nora appears in four parts the author looked at and moves nothing in them
      When the author opens Comprobar or Métricas
      Then a card says «Nora aparece en 4 partes seguidas … y no mueve nada», with a sentence where she appears
      And a part the author has not looked at ends the run, and nothing blocks

    @brief:character-function @id:charfunc-7
    Scenario: An announced arc that does not advance for N parts
      Given the outline names the arc "El deshielo" and no character moves it in the last 3 parts looked at
      When the author opens Comprobar or Métricas
      Then a card says the arc is announced and has not advanced, where it was announced, and when it last advanced
      And a closed or abandoned arc raises no warning

  @assumed
  Rule: The root card shows a strip of the character's function, part by part

    @brief:character-function @id:charfunc-8
    Scenario: The strip of a character and of an arc
      Given Iris moves "El deshielo" in the first part
      When the author opens the root of Iris, and then the root of the arc
      Then Iris's card shows one cell for each part, filled where she moves something, with the part and what in its tooltip
      And the arc's card shows the parts that advance it

  @assumed
  Rule: Every editorial run can read the function

    @brief:character-function @id:charfunc-9
    Scenario: The agents read the function and are refused a character the work does not have
      When an agent calls read_character_functions, with a root id or without one
      Then it receives the strip of each character, the arcs and the warnings, and an id that is not a character of the work, "../x" or "/etc/passwd" is refused

    @brief:character-function @id:charfunc-10
    Scenario: The prompts name the tool
      Then the review craft lens, the chat, the draft and the close tell the agent to call read_character_functions

    @brief:character-function @id:charfunc-11
    Scenario: Match the canvas's visual language
      Then the cards and the strip use the canvas's tokens, fonts and surfaces in light and dark
