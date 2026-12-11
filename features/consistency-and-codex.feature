Feature: Check consistency before publishing (goal #3)

  @id:consistency-1
  Scenario: Connect Codex with the author's ChatGPT account (E04)
    Given Codex is installed and signed out
    When the author connects Codex and completes its browser sign-in
    Then the Codex card shows connected with the author's ChatGPT account
    And Vivarium never reads or stores the credentials

  @id:consistency-2
  Scenario: A contradiction with the bible links to its root (E45)
    Given Daniel's root says he believed he was to blame for hours
    And the open part says he believed it for weeks
    When the author presses "Comprobar"
    Then the local norm result appears before the consistency result
    And a continuity comment on "semanas" opens Daniel's root

  @id:consistency-3
  Scenario: Someone knows a fact too soon (E46)
    Given a root records that Theo learns a fact in a later part
    And Theo acts on that fact in the open part
    When the author presses "Comprobar"
    Then a continuity comment identifies the premature knowledge and links its root

  @id:consistency-4
  Scenario: Consistency uses Codex when both services are connected
    Given Codex and Claude are connected
    When the author presses "Comprobar"
    Then Codex checks consistency
    And Claude is not started for the check

  @id:consistency-5
  Scenario: Claude checks consistency when Codex is disconnected (E50)
    Given Claude is connected and Codex is disconnected
    When the author presses "Comprobar"
    Then Claude checks consistency
    And the author sees that this time the same model drafts and reviews

  @id:consistency-6
  Scenario: The other service takes over when one fails (E50)
    Given Codex and Claude are connected
    When Codex fails during the consistency phase
    Then Claude completes the phase
    And the author sees which service took over

  @id:consistency-7
  Scenario: An audited run only reads and proposes through Vivarium's tools
    Given fake Codex and Claude executables are first on PATH
    When either service checks consistency
    Then its tool access is limited to Vivarium's MCP tools
    And its credentials are never read by Vivarium
    And findings do not alter any author text
    And the integrity audit stops the run and withholds findings if an unauthorized write occurs

  @id:consistency-8
  Scenario: Check and Connections match the artboards in both appearances
    When the author opens the check phase and the Codex connection states in light and dark
    Then the working states match the Check and Connections artboards
