Feature: Discuss review comments
  The author can ask their editorial team about a specific fragment and decide
  whether to apply any suggested change.

  @discuss-1
  Scenario: Reply to a review comment (E38)
    Given Claude Code is connected and a review comment has a proposal
    When the author replies "No, Iris doesn't know yet"
    Then Claude Code receives the comment and its conversation
    And the answer appears in the same thread
    And the card shows the revised proposal when Claude supplies one

  @discuss-2
  Scenario: Send an author's comment to the AI (E39)
    Given Claude Code is connected and the author has selected a fragment
    When the author sends their own comment on the fragment to the AI
    Then the answer appears in the author's comment thread with a proposal if supplied

  @discuss-3
  Scenario: Filter comments by label and status (P8)
    Given a branch has open and resolved comments with different labels
    When the author selects a label and a status
    Then the panel shows only comments matching both filters

  @discuss-4
  Scenario: Choose lenses before reviewing (P8)
    Given the review offers craft, voice, tone, continuity and norm, with the first four checked
    And norm reads "Norma · se hace al comprobar" and starts unchecked, because the check does it (owner decision of 2026-12-11, following the canvas)
    When the author unchecks a lens and starts the review
    Then the review uses only the checked lenses

  @discuss-5
  Scenario: Keep threads with their comments
    Given the author and Claude Code have exchanged messages in a thread
    When the author reopens the branch
    Then the thread and its current proposal are restored from the comments file written through the store

  @discuss-6
  Scenario: Keep discussion proposals on the card
    When Claude Code answers a discussion through Vivarium's MCP tools
    Then any proposal can update only the comment being discussed
    And the author's manuscript stays byte-identical until the author accepts a proposal
