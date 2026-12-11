Feature: Connect Claude Code and review a branch
  Vivarium launches the author's official Claude Code using its own sign-in.
  The agent reads and proposes through Vivarium's authenticated MCP server.
  The store keeps comments beside the prose, and the author decides what to apply.

  Scenario: review-1 Claude Code connection states (E01–E03, E05)
    Given the author opens Connections
    Then the Claude card shows whether Claude Code is missing, signed out, connected, or failed
    And a missing installation links to the official setup instructions
    When the author chooses Connect on an installed CLI
    Then the CLI opens Anthropic's sign-in in the browser
    And the connected card shows the account reported by the CLI
    And the author can continue without AI

  Scenario: review-2 Credentials stay with Claude Code
    When Vivarium checks the connection, signs in, or starts a review
    Then it uses the Claude Code executable on the author's login-shell PATH
    And Vivarium never reads Claude credential files or the Keychain
    And the child environment contains neither CLAUDE_CODE_OAUTH_TOKEN nor ANTHROPIC_ variables

  Scenario: review-3 Claude Code receives the read-only spawn contract
    When a review starts
    Then Claude Code runs non-interactively with the read-only flags and project hooks disabled
    And strict MCP configuration supplies a fresh Vivarium loopback endpoint and a bearer reference expanded from the child's environment
    And the bearer token is absent from arguments and files, and the listener closes when the review ends
    And Claude loads no user, project or local settings and uses no built-in file or shell tools

  Scenario: review-3b Cancellation and shutdown reap Claude Code
    Given a connection check, sign-in or review has started
    When the author cancels the pending operation or quits Vivarium
    Then Vivarium stops the corresponding subprocess and waits for it to exit
    And shutdown starts no further connection check

  Scenario: review-4 Review comments arrive on their fragments (E35)
    When the author chooses Review on a part
    Then the progress line names what Claude is reading
    And comments appear as they arrive, anchored to their quotes with a label, rationale and proposal
    And a continuity comment can link to the validated root it contradicts

  Scenario: review-4b Review respects the author's selection (P8)
    Given the author selects part of the prose
    When they choose Review
    Then the manuscript tool returns only the selected passage
    And proposals outside the saved selection are refused

  Scenario: review-5 Reviewing preserves the author's files
    When Claude reads the work and proposes comments
    Then Vivarium checks the open work during and after the review, including its own review metadata
    And Vivarium recognizes its store writes, including this branch's comments and decision log appends
    And an unauthorized change stops the review, even if the original prose bytes are restored
    And the check never follows links or opens files under hidden directories outside the work metadata

  Scenario: review-6 Project configuration stays inert
    Given the work has a Claude Code hook and an MCP server in its own folder
    When the author reviews a part
    Then neither the hook nor the server runs

  Scenario: review-7 An interrupted or unavailable review offers a next action (E06)
    Given Claude does not report Vivarium as connected in its init message
    When the author reviews a part
    Then the run stops and the author can retry
    And a failed tool call or a lost MCP connection also stops the review with retry available
    And when Claude reaches its usage limit, the stopped lens and retained comment count are shown
    And when Claude Code is missing or signed out, Review stays disabled in the toolbar

  # Assumed after the owner's test with the real Claude on 2026-12-11: the model reads other branches for context.
  @assumed
  Rule: review-7 A read Vivarium refuses because it is outside the part under review is answered with a refusal and the review goes on. A failed comment creation, an integrity change or a lost MCP connection still stops it with retry available.

  Scenario: review-8 Welcome, Connections and review match their artboards
    When the author uses either appearance
    Then Welcome, Connections and review keep the drawn layout and state styling
    And only working connections and actions are shown

  @assumed
  Rule: Claude Code administrator policies can force-enable hooks, plugins or MCP servers. Vivarium cannot override managed settings and stops the review when it detects an unauthorized change within the open work.

    Scenario: review-9 A managed write is reported
      When a managed hook changes a file covered by the open work integrity check
      Then Vivarium stops the review and reports the integrity failure
