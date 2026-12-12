Feature: One context pack per task, and an independent second reading before a part is approved

  # Pieces 9 and 10 of the plan of 2026-12-12 (what «Mírame otra vez» taught us). The orchestrator choices below are
  # marked @assumed and cite the owner decision of 2026-12-12: "build all phases tonight".

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And part 1 of chapter 5 is published and part 2 is a draft
    And the space is a git repository with no uncommitted changes

  @assumed
  Rule: Each task is given, in one call, what it needs and no more (owner decision of 2026-12-12)

    @brief:context-packs @id:packs-1
    Scenario: A pack holds only the pieces its task needs
      When an agent calls "read_task_context" for each of the tasks "write", "review", "plan", "close" and "chat"
      Then "write" holds the part, the decisions, the rules, the caps, the plan, the end of the part before, who knows what, the threads, the outline, the voice and the canon lines
      And "plan" holds no rules, caps, voice or canon, and "close" holds «Dónde estamos» and no outline

    @brief:context-packs @id:packs-2
    Scenario: The pack says what the files say and points to the full read of each piece
      Given the outline has a section for each part and the plan of the episode is written
      When an agent asks for the pack of part 2
      Then it holds the outline section of part 2 and not the others, the episode's plan, the end of part 1 marked as published, and the decisions in force with the phrases never to write
      And each piece names the read that gives it whole

    @brief:context-packs @id:packs-3
    Scenario: A draft and a published part are told apart
      Given what Iris learns in part 2 is only told by a part that is a draft
      When an agent asks for the pack of part 2 and of part 1
      Then part 2 says it is a draft and marks what is known only through a draft, and part 1 says its text is locked

    @brief:context-packs @id:packs-4
    Scenario: A scene narrows the pack to who is there and the rules of its kind
      Given part 2 has two scenes and only Nora is in the second, which is an intimate scene
      When an agent asks for the pack of that scene
      Then who knows what, the canon lines and the rules are those of Nora and of intimate scenes, and the end of the scene before is given

    @brief:context-packs @id:packs-5
    Scenario: A pack never holds what the run's own reads would refuse it
      Given a review of part 2
      When it asks for its pack
      Then the end of part 1 is named as withheld and its words are not in the answer, and the pack of any other part is refused

    @brief:context-packs @id:packs-6
    Scenario: A pack never passes its cap
      Given the work holds forty decisions, forty rules and forty characters with long texts
      When an agent asks for any pack
      Then it is at most 24000 characters, each list is capped and says its total

    @brief:context-packs @id:packs-7
    Scenario: An id that leaves the work is refused and nothing outside is read
      When an agent asks for a pack with the branch "../index.md", an absolute path, "branches/../index.md" or an empty one, or a scene that is not one of the part's
      Then each is refused and no file outside the work's own branches is opened

    @brief:context-packs @id:packs-8
    Scenario: Every editorial run starts from its pack
      When the author starts a review, a conversation, a draft or a cycle close
      Then the agent's first words of work are "read_task_context" with the task of that run, and what it answers is the pack the engine computes

  @assumed
  Rule: Before a part is approved, and after an AI draft is accepted, another model reads it afresh and leaves comments only (owner decision of 2026-12-12)

    @brief:second-reading @id:second-1
    Scenario: The other model reads what an AI wrote
      Given an AI draft written by Claude was accepted into part 2 and Codex is connected
      Then Codex reads part 2 by itself in a fresh run that begins from the pack, its findings are comments, and the panel says "Segunda lectura · Codex · 1 comentario"
      And the decision log holds a line saying it ran, who read, who wrote and how many comments it left

    @brief:second-reading @id:second-2
    Scenario: With no other model, the same one reads in a new run that shares nothing
      Given an AI draft written by Claude was accepted into part 2 and only Claude is connected
      Then Claude reads it in a new run, and the approve control says "Con Claude otra vez, en una lectura nueva que no comparte nada con la escritura."

    @brief:second-reading @id:second-3
    Scenario: Pressing «Aprobar…» runs the reading by default and shows that it ran
      Given the setting «Segunda lectura antes de aprobar» is on and the author wrote part 2
      When the author presses "Aprobar…" in its header
      Then the popover says "Segunda lectura con Claude en curso…" and then "Segunda lectura hecha con Claude: 1 comentario."
      And pressing "Aprobar" approves it, and the text of part 2 is as it was but for its status line

    @brief:second-reading @id:second-4
    Scenario: The reading only leaves comments
      When a second reading ends
      Then part 2's file is byte for byte as it was before it, the findings are open comments the author decides one by one, and the run could not write anything else

    @brief:second-reading @id:second-5
    Scenario: With the setting off the app only offers it
      Given the setting is off
      When the author presses "Aprobar…"
      Then nothing runs and the popover offers "Hacer segunda lectura"
      And approving without it writes a line in the decision log saying it was skipped because it is off

    @brief:second-reading @id:second-6
    Scenario: With no model connected the approval says so and goes on
      Given neither Claude nor Codex is connected
      When the author presses "Aprobar…"
      Then the popover says "No hay ningún modelo conectado para la segunda lectura." and "Aprobar" still approves, with the history saying why there was no reading

    @brief:second-reading @id:second-7
    Scenario: The author can go on without waiting
      Given the second reading is running
      When the author presses "Aprobar sin esperar"
      Then the reading stops, the part is approved and the history says the author went on without it

    @brief:second-reading @id:second-8
    Scenario: The setting lives in Ajustes
      When the author opens «Modelos y salud» in Ajustes
      Then the switch "Segunda lectura antes de aprobar" is on, and turning it off or on is kept in the author space's settings

    @brief:second-reading @id:second-9
    Scenario: The history is read from the decision log and goes stale with the text
      Given a second reading ran on part 2
      When the author edits part 2
      Then the popover no longer says it ran, because that reading was of other text
