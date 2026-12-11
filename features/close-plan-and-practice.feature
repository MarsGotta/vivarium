Feature: The cycle close also proposes the episode's plan and the practice log

  Owner decision of 2026-12-11: every feature the design canvas draws belongs to the first version.
  Cierre.dc.html draws two more groups beside the roots, where we are and the voice.

  @closeplan-1
  Scenario: A group for what the part leaves open in the episode's plan (P11)
    Given a part is published and its episode has a plan
    When the close's agent finds a point of the plan the part leaves open
    Then the close shows a group named by the kit's plan label, "Plan del episodio", with "queda por decidir"
    And its card shows the question left for the author, with "Aceptar", "Editar" and "Rechazar"
    And a quote that is not in the plan is refused and leaves no card
    And the count "N de M aceptadas" includes it

  @closeplan-2
  Scenario: Accepting the plan proposal changes only the quoted passage, through the store (P11)
    Given the plan proposal is pending
    When the author accepts it, or edits its text and accepts
    Then the episode's plan file holds the replacement in place of the quote and every other byte is as it was
    And the decision is logged with the proposal, its target and who decided
    And when the plan changed since the proposal, nothing is written and the card says the text changed

  @closepractice-1
  Scenario: A group for one dated entry of the practice log (P11)
    Given the author space has a practice guide
    When the close's agent reads the guide and the part
    Then the close shows "Bitácora de práctica" with one entry, with "Aceptar", "Editar" and "Rechazar"
    And asking for the same entry twice leaves one card
    And without a practice guide the agent is given no tool to propose an entry

  @closepractice-2
  Scenario: Accepting the entry adds it to practice/practice-log.md, newest first (P11, on-disk format)
    Given the entry is pending
    When the author accepts it
    Then the author space's practice/practice-log.md holds a "## YYYY-MM-DD" section with the entry above the older ones
    And a log that does not exist yet is created with the kit's title
    And the decision is logged, and rejecting the entry writes no file
