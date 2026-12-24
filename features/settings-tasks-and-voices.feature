Feature: One list of tasks, a work's own models, and one skill for each voice
  The eight tasks (chat, draft, review, consistency, close, migration, presence, light) are one list in the engine.
  Who runs a task and the model it asks for are read from the space's agent settings, with the work's own settings
  laid over them. Exporting the voice writes one skill for each kind of writing that has a voice.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it

  Rule: One enum names the eight tasks

    @brief:round-11-settings @id:settings-tasks-1
    Scenario: «Consistency» is one task and keeps its old name in the settings file
      When the author chooses a model for the consistency check in Ajustes
      Then the space's ".vivarium/agent/settings.json" holds the choice under "scene", as it always did
      And the run of the check reads that choice and the settings screen lists eight rows

  Rule: A work's settings can move a task between Claude and Codex

    @brief:round-11-settings @id:settings-tasks-2
    Scenario: The work's own settings go over the space's
      Given the space sends the chat to Codex
      And the work's ".vivarium/agent/settings.json" names "claude" for the chat and "codex" for the review
      When a chat or a review starts in that work
      Then the chat runs on Claude and the review on Codex
      And the space's settings are unchanged and a run outside the work still follows them
      And while Codex is not connected every task runs on Claude whatever the work says
      # @assumed: the Ajustes board draws no control for a work's own models, so the layer is read from the file.

  Rule: Exporting the voice writes one skill for each voice

    @brief:round-11-settings @id:settings-tasks-3
    Scenario: A space with two kinds of writing that have a voice
      Given the space keeps a narrative voice and a poetry voice
      When the author exports the voice as a skill and chooses "SKILL.md" in a folder of her own
      Then the folder holds "SKILL-narrative.md" and "SKILL-poetry.md", each with only its own voice and a name that tells which
      And a space with one voice still writes exactly the file she chose
      # @assumed: with several voices the chosen name is only the base of each file's name.
