Feature: Check who is present in a scene, with the AI on demand

  The names, the dialogue, the list of who is present and the part's point of view put a character in a scene
  with plain code. What that code cannot see is a character only a pronoun refers to («ella le sujetó la mano»).
  The author can ask the fast model to look for them. It only proposes, with a quote of the scene, and the author
  accepts or dismisses each proposal: nothing enters a scene without her, and nothing runs on its own.

  Background:
    Given the author space is a git repository with no uncommitted changes
    And the work "Tidewater" has the characters "Nora Vance" and "Iris Calloway" and the relationship "Nora e Iris"
    And a part of three scenes names only Iris in the first, only Nora in the second and both in the third
    And the second scene says «Ella le sujetó la mano» of Iris

  @assumed
  # Orchestrator choice under the brief of 2026-12-13: the check is only ever started by the author.
  Scenario: presence-1 Check a relationship's scenes with the AI, after saying what will be read
    When the author presses "Comprobar con IA" on the page of "Nora e Iris"
    Then a calm line says what it will read, for example "Leerá 3 escenas de 2 partes.", with no counter or pressure
    And nothing has run yet, and "Comprobar" starts the check and "Ahora no" leaves it
    And the AI reads only the scenes where one of the two is present and the other is not

  @assumed
  Scenario: presence-2 Accept a proposal and the relationship counts the scene
    Given the AI proposed Iris Calloway in the second scene with the quote «Ella le sujetó la mano»
    Then a quiet card says "Según la IA, Iris Calloway está en la escena 2" with the quote, "Aceptar" and "Descartar"
    And the author's text is unchanged until she accepts
    When the author accepts it
    Then the scene's marker says Iris Calloway is present because the AI proposed it and she accepted, apart from the list she writes herself
    And the relationship counts that scene, with the reason "según la IA (aceptado)"
    And only the marker changed, through the store, and the part open in the editor shows the same prose

  @assumed
  Scenario: presence-3 A dismissed proposal does not come back for the same text
    Given the AI proposed Iris Calloway in the second scene
    When the author dismisses it
    Then the card goes away and the scene is not read again by the next check
    And the same proposal is dropped if the scene's text is the same, and offered again if the text changed

  @assumed
  Scenario: presence-4 Check a part from Comprobar
    Given the part is open in the editor and "Comprobar" is open
    When the author presses "Comprobar quién está", says yes to what it will read and accepts the proposal
    Then the proposal appears as a card in the panel, the name is saved in the scene's marker and the editor shows the part again with every word it had

  @assumed
  Scenario: presence-5 Stop a running check
    Given the check is running
    When the author presses "Detener"
    Then the run ends, the panel says it stopped and offers the check again, and nothing was kept or written

  @assumed
  Scenario: presence-6 Without an AI connected the button explains it calmly
    Given neither Claude Code nor Codex is connected
    When the author presses "Comprobar con IA" and then "Comprobar"
    Then a calm line says to connect one in Ajustes and that nothing changes meanwhile
    And no file of the work changed

  @assumed
  Scenario: presence-7 The task has its own model, and Codex checks at low effort
    Given "Comprobar quién está" is a task of "Modelos y salud" with Claude and Codex as choices
    When the author chose Codex for it and runs the check
    Then Codex runs with the model she configured and low reasoning effort, read-only, with only Vivarium's tools
    And it can read scenes and characters and propose, and can do nothing else

  @assumed
  Scenario: presence-8 Only a quote of the scene for a character of the work is kept
    When the AI proposes a presence whose quote is not in the scene's saved text, or whose root is not a character of the check
    Then the engine refuses it with the reason and keeps nothing
    And a presence the names, the dialogue, the list or the point of view already show is dropped

  @assumed
  Scenario: presence-9 The check runs on the fast model with every isolation flag
    When Claude Code runs the check
    Then it is launched with the fast model, the one it falls back to when that is busy, and low effort
    And it keeps the restrictions every editorial run has: only Vivarium's tools, no settings, no hooks, no memory, no saved session
