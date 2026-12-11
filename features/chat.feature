Feature: Chat with the work open

  @chat-1
  Scenario: Think through the story with Claude (E29)
    Given Claude is connected and Tidewater is open on a branch
    When the author asks how Theo could discover the plan
    Then the answer uses the work's roots and what is published
    And the panel quietly names the context in a "Leyendo: …" line while Claude reads it
    And the conversation header shows which model is answering
    And changes to a root, a plan or the Outline arrive as cards with a marked-up change and Accept, Edit and Reject

  @chat-2
  Scenario: Accept a change from the chat (E30)
    Given a chat card proposes a change to the relationship between Daniel and Iris
    When the author edits the proposed wording and accepts it
    Then the root changes through the store and the graph is recomputed
    And the decision log records the acceptance and the author's rewrite

  @chat-3
  Scenario: Reject a change from the chat (E31)
    Given a chat card proposes a change to a work document
    When the author rejects it
    Then no work document changes
    And the decision log records the rejection

  @chat-4
  Scenario: Ask for a prose fix (E32)
    Given the author has quoted a paragraph from a branch in the chat
    When the author asks Claude to fix it
    Then the fix arrives as a proposal on that branch
    And its prose stays byte-identical until the author accepts the fix

  @chat-5
  Scenario: Ask about a selection (E33)
    When the author selects a fragment and chooses Ask the AI
    Then the chat opens with that fragment quoted and its branch as context
    And the author can write their question before sending

  @chat-6
  Scenario: Return to a conversation
    Given the author has exchanged messages and received proposal cards
    When they return to the work and open the conversation
    Then its messages and cards are still there
    And the conversation is kept through the store under .vivarium/conversations/ in the work's versions

  @chat-7
  Scenario: Keep writing as the chat changes state
    When Claude is thinking, reaches a usage limit, disconnects or stops with an error
    Then the panel shows the corresponding quiet state and keeps the conversation
    And a partial answer remains visible if the reply is interrupted
    And the author can retry the failed reply without sending a second copy of their question
    And the editor stays available

  @chat-8
  Scenario: Read the chat in light and dark
    Given the author opens the chat in either appearance
    Then its conversation list, header, messages, proposal card, composer and states match the chat artboards
    And the panel shows only working controls
