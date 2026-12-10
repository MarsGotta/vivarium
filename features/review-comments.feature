Feature: Review comments on a branch
  Comments belong to the work and its versions. The store keeps version 1 comments
  in .vivarium/leaves/<branch path inside the work>.json, outside the Markdown.
  Each anchor keeps its exact quote and up to 32 characters of context on each side.

  @comments-1
  Scenario: Open a branch with review comments
    Given a branch with open comments stored in its leaves file
    When the author opens the branch and its Comments tab
    Then each comment highlights its fragment
    And the cards show label, quote, rationale and any proposal in text order

  @comments-2
  Scenario: Accept a proposal
    When the author accepts an open comment with a proposal
    Then exactly the quoted fragment is replaced through the store
    And the comment is accepted and the decision log records the AI proposal and the author's acceptance
    And one Command-Z undoes the replacement

  @comments-3
  Scenario: Reject a proposal
    When the author rejects an open comment and chooses an optional reason of Error or Style
    Then the prose is unchanged
    And the comment and decision log record the rejection and its reason

  @comments-4
  Scenario: Keep a note on a selection
    When the author selects prose, chooses Comment, and keeps a note for themselves
    Then the note is stored as the author's own comment on the selection

  @comments-5
  Scenario: Keep a deleted anchor detached
    Given a comment on a fragment with a repeated quote elsewhere in the branch
    When the author deletes the commented fragment
    Then the comment keeps its original quote in the detached section
    And it stays detached after reopening the app

  @comments-6
  Scenario: Keep comments across launches
    When the author closes and reopens the app with open comments
    Then the comments are still on their fragments

  @comments-7
  Scenario: Refuse a stale proposal
    Given the quoted fragment has changed since the proposal was made
    When the author tries to accept the proposal
    Then the card explains that the proposal cannot be applied
    And the current prose is preserved and the comment stays open

  @comments-8
  Scenario: Show review comments as drawn
    Given a branch with open review comments
    When the author opens the Comments tab in light and dark appearance
    Then the Comments tab, its cards and the highlighted text match the light and dark artboards
    And the regions keep their drawn sizes and only working controls are shown
