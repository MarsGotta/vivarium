Feature: Codex can write and talk, and Vivarium says when one model both writes and checks

  Owner decision of 2026-12-11: every feature the design canvas draws belongs to the first version,
  so the chat and the drafts can run with Codex, with the same safety contract as Claude's.

  @codexai-1
  Scenario: Follow a conversation with Codex when Claude reaches its limit (P7, E06)
    Given Claude and Codex are connected and a chat turn stopped at Claude's usage limit
    Then the alert says "Puedes seguir esta conversación con Codex." and offers "Seguir con Codex" instead of "Reintentar"
    When the author chooses "Seguir con Codex"
    Then the same question is answered by Codex, read-only and through Vivarium's tools only
    And the conversation file keeps "codex" as its model, so the next question goes to Codex too
    And no file of the work changes and nothing Codex returned is applied without the author's decision

  @codexai-2
  Scenario: The chat's model menu enables Codex while it is connected (P7)
    Given Claude and Codex are connected
    When the author opens the model menu of a conversation
    Then Codex is offered with "Conectado" and Claude and Codex are both radio items
    And choosing Codex moves that conversation to Codex from its next question, with no change to Settings

  @codexai-3
  Scenario: Use Codex for one draft when Claude reaches its limit (P9, E06)
    Given Claude and Codex are connected and a draft stopped at Claude's usage limit
    Then the editor offers "Usar Codex esta vez" beside "Esperar"
    When the author chooses it
    Then the status bar says "Codex está escribiendo un borrador" and the draft task keeps its own model
    And the draft arrives with the note and the block header "Borrador de Codex"
    And the draft is not saved in the branch file until the author accepts it

  @codexai-4
  Scenario: A Codex that is not connected is never offered (P7, P9)
    Given Claude is connected and Codex is not
    When Claude reaches its limit in the chat or in a draft
    Then the notice offers "Reintentar" or "Esperar" only

  @codexai-5
  Scenario: The notice says why one model both writes and checks (E50)
    Given Claude writes the drafts and answers the chat
    When the consistency check is done by Claude because Codex is disconnected
    Then an alert says "Esta vez redacta y revisa el mismo modelo" with the reason and "Conectar Codex"
    And when Codex's session expired the action reads "Volver a conectar"
    And when the author chose Claude for the consistency check the alert gives no action
    And when Codex writes the drafts and the chat the alert is not shown

  @codexai-6
  Scenario: Codex closes a cycle when the author gave it the close (P11)
    Given Codex is connected and the author chose it for "Cierre de ciclo" in "Qué modelo hace cada tarea"
    When the author closes the cycle of a part
    Then Codex prepares the proposals and the status bar says "Codex · listo"
    And nothing is written in the work until the author accepts a proposal

  @codexai-7
  Scenario: Codex brings a folder in when the author gave it that (P4)
    Given Codex is connected and the author chose it for "Migración" in "Qué modelo hace cada tarea"
    When the author asks the AI for the proposal of a folder
    Then Codex reads the folder through Vivarium's tools and proposes the groups
    And each group the AI took from a file says "por la IA"

  @codexai-8
  Scenario: A command Codex runs reaches nothing of the author's
    Given a run of any task with Codex
    When Codex runs a command of its own
    Then the command cannot read the author's folders, write any file or use the network
    And Codex reads the work and proposes only through Vivarium's tools
