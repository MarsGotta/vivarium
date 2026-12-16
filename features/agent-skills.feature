Feature: The chat uses the author's skills, as the author chooses

  The author's working methods live in her space as skills (skills/<name>/SKILL.md). The agents have no file tools, so
  Vivarium serves them through two read-only tools, lists them in the chat's prompt, and lets the author decide how each
  one is used. Phase 0 of the agent layer in "Agentes Hermes y OpenClaw para Vivarium".

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space holds the skills "oficio-narrativo", "voz-de-la-autora" and "bocetos-privado" under "skills/"

  @assumed
  Rule: "read_skill" serves a skill's SKILL.md, or one .md or .txt file inside its folder, and nothing else; "list_skills" says what there is

    @brief:agent-skills @id:agent-skills-1
    Scenario: A skill is read whole, and so is a reference inside it
      When the chat calls "read_skill" with "oficio-narrativo", and again with the path "references/reglas.md"
      Then it gets the text of "SKILL.md" and then the text of that file
      And the turn's "Leyó:" line names "oficio-narrativo" under the answer
      And no file of the space changes

    @brief:agent-skills @id:agent-skills-2
    Scenario: What leaves the skill's folder, is not text or is a script is refused and never run
      When a run asks "read_skill" for an absolute path, a path with "..", a symlink that leaves the folder, a script, a binary file, a name with a separator or a skill that does not exist
      Then each is refused with a reason, nothing outside the skill is read and nothing is executed

    @brief:agent-skills @id:agent-skills-3
    Scenario: A long file comes in parts that say where to go on
      Given a text file of a skill is longer than one answer holds
      When "read_skill" reads it
      Then the answer stops at a limit, says it was truncated and gives the offset to read on

    @brief:agent-skills @id:agent-skills-4
    Scenario: The work's own skill wins over the space's, and the work's folder is never created
      Given the work holds ".vivarium/agent/skills/oficio-narrativo/" and the space holds a skill of the same name
      When a run reads "oficio-narrativo"
      Then it gets the work's skill, and "list_skills" says it comes from the work
      And a work without that folder still reads the space's skills and no folder is created in it

    @brief:agent-skills @id:agent-skills-5
    Scenario: The tools are offered in the chat, the review and the close, and nowhere else
      When a chat, a review or a cycle close starts
      Then "list_skills" and "read_skill" are among its tools and both say they only read
      And the server that only comments on the open work does not offer them

  @assumed
  Rule: The chat's prompt lists the active skills in about 1,500 characters, tells the model to read one when its description fits and to name the skills it used

    @brief:agent-skills @id:agent-skills-6
    Scenario: The prompt indexes the skills with their descriptions, Claude and Codex alike
      When a chat turn runs on Claude, or on Codex
      Then the prompt holds one line for each skill with its name and its description, and the instruction to read with "read_skill" and to say which skills were used
      And the skills part of the prompt is no longer than about 1,500 characters, and says how many skills it left out when it had to

  @assumed
  Rule: In «Ajustes», «Skills» gives each skill of the space a mode, kept in the space's settings

    @brief:agent-skills @id:agent-skills-7
    Scenario: «Siempre» asks for the skill at the start of every turn
      Given the author set "voz-de-la-autora" to «Siempre»
      When a chat turn runs
      Then the prompt tells the model to read "voz-de-la-autora" with "read_skill" at the start of the turn
      And the skill is still in the index

    @brief:agent-skills @id:agent-skills-8
    Scenario: «Nunca» hides the skill and refuses it
      Given the author set "bocetos-privado" to «Nunca»
      When a chat turn runs and asks for it by name, or with a path inside it
      Then the prompt and "list_skills" do not mention it and "read_skill" refuses it as if it did not exist

    @brief:agent-skills @id:agent-skills-9
    Scenario: The author chooses the modes in Ajustes and the choice is kept in ".vivarium/space.json" only
      Given the author opens Settings, on «Skills»
      Then every skill of the space is listed with its description and «Cuando haga falta» chosen
      When the author chooses «Siempre» for one skill and «Nunca» for another
      Then ".vivarium/space.json" holds both modes under "skills" and no file inside "skills/" changes
      When the author chooses «Cuando haga falta» again
      Then the entry is removed

  @assumed
  Rule: The author can hide a skill, and the skills about social networks and brand are hidden until she shows them: no run is offered a hidden skill or may read it (the author's decision of 16 December 2026)

    @brief:agent-skills @id:agent-skills-12
    Scenario: A skill with «redes» or «marca» in its name is hidden by default, «Ocultar» and «Mostrar» change it, and no run reaches a hidden skill
      Given the space also holds the skills "metricas-redes-2026", "piezas-marca-2026" and "planificar-redes-2026" under "skills/"
      When the author opens Settings, on «Skills»
      Then they are not among the listed skills but in a folded group «Ocultas (3)» at the foot, each with «Mostrar», and every listed skill has «Ocultar»
      When the author shows "piezas-marca-2026" and hides "oficio-narrativo"
      Then ".vivarium/space.json" holds both choices under "hiddenSkills" (an explicit show wins over the default), and showing "oficio-narrativo" again removes its entry
      And no file inside "skills/" changes
      When a chat turn runs
      Then the prompt and "list_skills" do not mention a hidden skill, and "read_skill" refuses it, with or without a path, whatever its mode

  @assumed
  Rule: Every launch turns the agents' own memory off

    @brief:agent-skills @id:agent-skills-10
    Scenario: Claude runs with its automatic memory off
      When Vivarium launches Claude Code for any task
      Then the process has CLAUDE_CODE_DISABLE_AUTO_MEMORY set to 1, besides the isolation flags it already had

    @brief:agent-skills @id:agent-skills-11
    Scenario: Codex runs with memories and hooks off, and its memory and bundled skills settings off
      When Vivarium launches Codex for a chat, a draft or a check
      Then the command has "--disable memories" and "--disable hooks" whatever "codex features list" says
      And it sets memories.generate_memories, memories.use_memories and skills.bundled.enabled to false
      And CODEX_HOME is not moved and no credential is read
