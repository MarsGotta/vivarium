Feature: Show Codex when its command is missing
  The connections screen draws three cards always: Claude, Codex and the local dictation. When the Codex command
  is not on the Mac, its card says so and offers to install it, as Claude's card does for Claude Code.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it

  Rule: The Codex card is always there

    @brief:codex-card @id:codex-card-1
    Scenario: The command is missing
      Given Claude is connected and Codex is not installed
      When the author opens the connections
      Then there is a Codex card with "No instalado", the explanation, «Instalar Codex» and «Ya lo tengo»
      And «Continuar» is enabled because Claude is connected

    @brief:codex-card @id:codex-card-2
    Scenario: «Instalar Codex» opens the instructions and «Ya lo tengo» looks again
      Given Codex is not installed
      When the author presses «Instalar Codex»
      Then the Mac is asked to open OpenAI's instructions for Codex and nothing is written
      When Codex is installed and the author presses «Ya lo tengo»
      Then the card shows Codex as it is now
