Feature: Ask the AI to fill a new root

  Scenario: fill-1 The AI proposes, the author creates (R3)
    Given Claude is connected and a type and a name are typed
    When the author presses "Pedir a la IA que la rellene"
    Then the fields and the text of the AI appear marked as a proposal in the form
    And nothing is written until the author creates the root

  Scenario: fill-2 The proposal stays editable
    When the author changes a proposed field and creates the root
    Then the file holds the author's words

  Scenario: fill-3 Without an AI connected the button is disabled
    Given no AI is connected
    Then the button is disabled and says it needs one

  Scenario: fill-4 A failure leaves the form as it was
    When the AI refuses or fails
    Then the form says so and nothing is written

  Scenario: fill-5 The AI reads nothing but the prompt
    Then the run has no tools, no MCP servers and no access to the author's files
