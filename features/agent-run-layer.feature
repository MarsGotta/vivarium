Feature: Reviews, closes and drafts get the same fixed layer as the chat (decided 20 December 2026)

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" and its text
    And the author wrote an identity for the team, a text about herself and a text about the work, and kept one memory of her space and one of the work

  Rule: A review, the close of a part and a draft are given the stable pieces the chat is given (the identity, the author's own text about herself, her text about the work and the two indexes of her memories), under the same caps, ahead of their own task, which stays in their message. They read her memories with the three reads of the chat, and they still only propose: none of them offers a proposal that writes a memory, a skill or her identity. The same holds for Claude and for Codex. A discussion of one comment is given both too (30 December 2026). A propagation is a small task of its own and is given neither

    @brief:agent-run-layer @id:agent-run-layer-1
    Scenario: A review is given the fixed layer
      When the author reviews a part
      Then the run starts with her identity, her text about herself, her text about the work and the indexes of her memories as the end of its system prompt
      And «dónde estás» and what the review asks stay in its message
      And the run is offered read_memory, search_memory and search_conversations, and no tool that writes a memory

    @brief:agent-run-layer @id:agent-run-layer-2
    Scenario: The layer of a run waits in the app's cache, for her alone, and goes with the run
      When a review has ended
      Then the file that held the layer was in a folder of the app's cache that only the author could enter, and no one else could read it
      And no file of the layer is left when the run ends
      And no file of her space changed

    @brief:agent-run-layer @id:agent-run-layer-3
    Scenario: The close of a part is given the fixed layer
      When the author publishes a part and the close starts
      Then the close starts with the same pieces as the end of its system prompt, offers the same three reads and no memory proposal
      And none of her files of the layer changed

    @brief:agent-run-layer @id:agent-run-layer-4
    Scenario: A draft is given the fixed layer, by Claude or by Codex
      When the author asks for a draft
      Then the draft starts with the same pieces, as the end of Claude's system prompt or as Codex's developer instructions
      And what the draft asks stays in its message, which holds none of the pieces

    @brief:agent-run-layer @id:agent-run-layer-5
    Scenario: A refused read of a memory does not end a review
      Given the model asks a review for a memory that does not exist
      When the server refuses it
      Then the review goes on, as it does for a skill that is not there

  Rule: A review or a close that says it is done but made a tool call that never reached Vivarium (the session to the tools was lost after the last call that did) did not finish: the author is told Claude could not connect to Vivarium's tools, and can retry

    @brief:agent-run-layer @id:agent-run-layer-6
    Scenario: A call that never arrived is no finished run
      Given the run's stream shows three tool calls and the server answered two
      When the run says it is done
      Then the run ends with «Claude no pudo conectar con las herramientas de Vivarium.» and the author can retry

  Rule: The integrity audit takes a folder of the work that was moved away and put back between two scans as a change, and takes the entries a folder gains or loses (the system's hidden files, Vivarium's own writes) as none

    @brief:agent-run-layer @id:agent-run-layer-7
    Scenario: A folder moved away and put back is a change
      Given a review is running and the audit has scanned the work
      When a folder of the work is moved away and put back before the next scan
      Then the next scan stops the review as a change outside Vivarium
