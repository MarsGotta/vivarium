Feature: The conversation of a new tree says when a reply changed the seed or proposed roots
  The product owner decided on 2026-12-11 that everything the design canvas draws belongs to the first version
  (NuevaObraConversacion). The line above a reply is deterministic: the engine compares the Zeed and the roots
  before and after the turn, and the model is not asked what it changed. The line is part of the conversation the
  author can leave and take up again.

  Background:
    Given Claude is connected and the author has chosen the name, Kit and form of a new tree in the prepared author space "fixtures/tidewater-space"

  Rule: Only a reply that changed something gets the line (E34)

    @brief:new-tree-seed-activity @id:seed-1
    Scenario: A reply that changed the seed and proposed two roots
      When the author tells the idea and the reply fills the central problem of the Zeed and proposes two roots
      Then above the reply the thread says "Semilla actualizada · 2 raíces propuestas" with a sprout, as NuevaObraConversacion.dc.html draws it
      And the field that changed, "Problema central", is drawn in moss on a tint until the author's next turn or until they edit it

    @brief:new-tree-seed-activity @id:seed-2
    Scenario: A reply that only proposes a root
      Given the conversation already holds the seed and two roots
      When the reply repeats the seed and proposes one new root
      Then above the reply the thread says "1 raíz propuesta" and no field of the seed is drawn as changed

    @brief:new-tree-seed-activity @id:seed-3
    Scenario: A reply that changes nothing has no line
      Given the conversation already holds the seed and two roots
      When the reply repeats the seed and proposes nothing
      Then the reply has no line above it and no field is drawn as changed

    @brief:new-tree-seed-activity @id:seed-4
    Scenario: The line is kept when the conversation is left and taken up again
      Given the thread holds a reply with its line
      When the author presses «Guardar y seguir luego» and later «Retomar la conversación»
      Then the same reply has the same line above it

    @brief:new-tree-seed-activity @id:seed-5
    Scenario: The author's own words in a field are never replaced or marked as changed
      Given the author wrote the central problem of the Zeed themselves
      When the reply proposes another central problem
      Then the field keeps the author's words and the line does not name the seed
