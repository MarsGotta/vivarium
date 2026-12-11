Feature: Ask for an AI draft when stuck

  @drafts-1
  Scenario: Request a draft from an empty branch or at the cursor (E42)
    Given Claude is connected and Tidewater is open on a branch
    When the author requests a draft
    Then the optional direction field is prefilled from the Outline and the branch's episode plan
    And the author can change or clear it before sending
    And the resulting draft is placed in the empty branch or at the requested cursor

  @drafts-2
  Scenario: Read a draft without saving it as prose (E42)
    When a draft arrives
    Then the branch shows a marked block with a note on what it advances, invents and decides without asking
    And autosaving the author's prose leaves the draft and its note out of the branch file

  @drafts-3
  Scenario: Rewrite and accept a draft (E43)
    When the author edits a draft in its block and accepts it
    Then the edited draft becomes ordinary prose through the store
    And the decision log identifies the drafted paragraphs the author accepted and those they rewrote
    And all other branch bytes survive the insertion

  @drafts-4
  Scenario: Ask for another version and restore an earlier one (E44)
    When the author requests another version of a draft
    Then the new version appears with its own note
    And the author can return to every previous version with its edits and note

  @drafts-5
  Scenario: Discard a draft
    When the author discards a draft
    Then it leaves the editor without changing the branch file
    And the stored version remains available to restore

  @drafts-6
  Scenario: Receive drafts through Vivarium's MCP tools
    When Vivarium starts the connected Claude Code for a draft
    Then the existing read-only spawn contract and write-integrity check apply
    And only a valid proposal submitted through Vivarium's MCP tools can become a draft
    And the draft block and its working controls match the light and dark artboards
