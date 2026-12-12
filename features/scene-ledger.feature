Feature: What each character knows and says, by scene

  Background:
    Given a prepared author space at "fixtures/tidewater-space" that holds "vivarium.yml" at its root
    And the work "tidewater" has characters, a secret "Las cartas" and scenes with dash dialogue

  @assumed
  Rule: A root's known-by line may name a scene after the part ("since part 2, scene sc2224"); the maps keep reading the part, owner decision of 2026-12-12

    @brief:scene-ledger @id:scene-ledger-1
    Scenario: Known since a scene
      Given "Las cartas" is known by Nora since part 2, scene 4
      When the author asks what Nora knows in each chapter, and an agent calls read_knowledge with scene 1 and with scene 4
      Then the chapter list says she knows it from that chapter, and the scene read says she learns it later, then that she knows it by now

  @assumed
  Rule: A nickname can be restricted to some speakers, from the character's own file, owner decision of 2026-12-12

    @brief:scene-ledger @id:scene-ledger-2
    Scenario: A character says a nickname that is not theirs to use
      Given Iris's file says only Nora and Theo say "Ris"
      And in a scene Mara says "—Ven, Ris —dijo Mara."
      When the author presses "Comprobar"
      Then a "Quién sabe" card quotes the line, names Mara and Iris, and says what to do
      And the nickname said by Nora, by Theo, by Iris herself or in narration raises nothing

    @brief:scene-ledger @id:scene-ledger-3
    Scenario: The field is in the character's form and is edited like the other records
      When the author opens Iris's root
      Then the form shows "Apodos que solo usan algunos" with a row for each user, the nickname and since where

  @assumed
  Rule: A character who refers to a fact before the scene where they learn it, or that the author says they never learn, is a warning, owner decision of 2026-12-12

    @brief:scene-ledger @id:scene-ledger-4
    Scenario: A fact referred to too early
      Given Nora learns of "Las cartas" in scene 4 and says "—¿Dónde están las cartas? —preguntó Nora." in scene 1
      When the author presses "Comprobar"
      Then a card quotes the line and says where she learns it

    @brief:scene-ledger @id:scene-ledger-5
    Scenario: A fact referred to by one the author says does not know it
      Given "Las cartas" lists Iris as not knowing it, and Iris says "—Dame el fajo —dijo Iris."
      When the author presses "Comprobar"
      Then a card says the root lists her as not knowing it

    @brief:scene-ledger @id:scene-ledger-6
    Scenario: The speaker is only what the text names
      Given a line has no tag and no narration naming a character, or its tag names only the one spoken to
      When the author presses "Comprobar"
      Then the line raises nothing

  @assumed
  Rule: The AI check reads the ledger and proposes only the indirect cases, owner decision of 2026-12-12

    @brief:scene-ledger @id:scene-ledger-7
    Scenario: The agents read who knows what at a scene
      When an agent calls read_knowledge with a scene id, or a branch and an index
      Then it receives who knows each fact by then, who learns it later and where, and the nicknames with who may say them
      And the consistency check's prompt names read_scene_checks and read_knowledge for scenes
      And an id outside the work, a "../" or an absolute path, is refused
