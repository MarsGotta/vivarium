Feature: Relate two roots

  Scenario: relations-1 Create a labelled relation from the root menu (E26)
    Given the work has the characters Nora Vance and Theo
    When the author opens "Nueva relación desde Theo…", picks Nora Vance, types the label "aliados" and creates it
    Then a relationship root between them holds the label "aliados"
    And the general map shows a line between Nora Vance and Theo labelled "aliados"

  Scenario: relations-2 Create a relation from a node of the map
    When the author opens the menu of a node and chooses "Nueva relación desde aquí…"
    Then the dialog opens with that root already chosen in «Entre»
    And creating it keeps the author on the map

  Scenario: relations-3 Refuse a root related to itself
    When the author chooses the same root on both sides
    Then "Crear relación" stays disabled
    And no file is written

  Scenario: relations-4 A pair has one relationship
    Given Nora Vance and Iris already have a relationship
    When the author creates a relation between them in either order
    Then that relationship opens and no file is written

  Scenario: relations-5 A root with no relation offers to add one
    Given Theo has no relation and no link
    When the author shows only his relations on the map
    Then the map says he has none and offers "Añadir una relación"

  Scenario: relations-6 Match the relation artboards
    Then the dialog and the root menu match their light and dark artboards

  @assumed
  Rule: A relation happens in a scene when both of its members are present in it, owner decision of 2026-12-12; a member is present for any of these reasons, each shown quietly beside the scene: the scene's marker lists them as present («presente», the author's word: when a scene lists anyone, only that list counts), the prose names them by name or alias with the same matching their own mentions use («nombre»), a line of dialogue is theirs or is said to them («habla», «le hablan»), or they are the point of view of the part («narra»); when one of them speaks to the other the scene is marked «hablan»; a part with no scene break is one scene, and a member only referred to by a pronoun is not seen

    @id:relations-7
    Scenario: The relation's page lists the scenes where both members are present, part by part
      Given Nora Vance and Iris Calloway are named in a scene of part 1 and in the second scene of part 2, which has scene breaks
      And "Nora e Iris" is written nowhere in the text
      When the author opens the root "Nora e Iris"
      Then the page shows "Coinciden en escena" above "Menciones", with "2 escenas en 1 capítulo"
      And each part lists its scene numbers in reading order, each with why each of them counts
      And "Menciones" is as it was

    @id:relations-8
    Scenario: A scene number opens the part at that scene
      When the author chooses "Esc. 2" of part 2
      Then part 2 opens at the first place in that scene where one of them is named

    @id:relations-9
    Scenario: A pair that never coincides says so and how to fix it
      Given Theo is present in no scene where Nora Vance is
      When the author opens the relation between Theo and Nora Vance
      Then the page says they have not coincided in any scene yet and that both names or aliases must be in the same scene
      And it suggests adding an alias if one of them is called differently
      And it offers to open each of the two roots

    @id:relations-10
    Scenario: Where a relation appears, the map, its own page and the AI's lists count its scenes, and the metrics leave relations out
      Given "Nora e Iris" is written nowhere in the text but the two are together in a scene
      When the author opens the relation or the metrics, or the AI lists the roots
      Then "Nora e Iris" appears in the chapter where they are together
      And the metrics list people and things, not relations, and count the pair in scenes, the unit of the relation's page

  @assumed
  Rule: The point of view of a chapter or a part is a character, kept in its own front matter; a part with none of its own takes its chapter's; the one who tells it is present in every scene of it, owner decision of 2026-12-12

    @id:relations-11
    Scenario: The narrator of a chapter is present in every scene of its parts
      Given the chapter's point of view is Nora Vance and part 1 names only Iris Calloway
      When the author opens the root "Nora e Iris"
      Then part 1 is listed with "Iris Calloway: nombre · Nora Vance: narra"

    @id:relations-12
    Scenario: The header says who narrates, takes the chapter's, and sets one of its own
      Given the chapter's point of view is Nora Vance
      When the author opens a part of it and sees its header
      Then the header says "Narra Nora Vance"
      When the author chooses Iris Calloway in "Punto de vista" and saves
      Then the header says "Narra Iris Calloway"
      And the part's front matter stores her root, through the store, and the chapter keeps its own
