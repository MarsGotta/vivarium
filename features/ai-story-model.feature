Feature: The AI knows where the story stands, keeps it coherent and writes in the author's voice

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository whose author identity is set

  @assumed
  Rule: Every editorial run (a review, a consistency check, a copy-edit pass, a draft, a chat and a cycle close) can read the author's voice with "read_voice": how they write today, the ideal voice with the passages they marked and the work and place of each, the gaps between them with an example quote and part each, what they confirmed or declined of the voice comments, the practice guide's current line and whether polish is on

    @brief:ai-story-model @id:story-model-1
    Scenario: A voice is read in every run with its examples and its evidence
      Given the author space holds an ideal voice with one marked passage from "Tidewater", a gap with its example, a practice guide whose "Ahora" says "Cortar los adverbios." and polish turned on
      And the author accepted one voice comment and declined another
      When Claude or Codex reviews, drafts, chats or closes a part
      Then "read_voice" answers with the marked passage, its work and its place, with the gap's title, quote and place, with the accepted and the declined voice comments and with the practice line
      And the prompts of the voice lens, the draft and the chat name "read_voice", and reading it writes no file

  @assumed
  Rule: The work's own documents, the tone, the Semilla (Zeed), the outline (Escaleta) and the plan of the current episode, can be read in every editorial run with "read_work_document", whole up to a cap, one at a time or all together

    @brief:ai-story-model @id:story-model-2
    Scenario: The documents are read where the tone lens, the draft and the chat need them
      Given the work holds "tone.md", "zeed.md" and "outline.md" and part 2 sits in an episode with a plan
      When a review, a draft or a chat asks for "read_work_document"
      Then it gets the tone, the Semilla, the outline and the plan of part 2's episode, each marked as truncated when it is longer than the cap
      And a document the work does not hold answers that it does not exist

  @assumed
  Rule: "read_story_state" answers where the story stands from the files and the index alone, wherever "list_branches" is offered, and every run's prompt starts by calling it

    @brief:ai-story-model @id:story-model-3
    Scenario: The snapshot says where the story stands
      Given part 1 is published, part 2 is a draft and the work has open comments, a "Dónde estamos" and a secret introduced in one chapter and named nowhere after
      When an agent calls "read_story_state"
      Then it gets the ordered tree with each branch's level, status, words and the day it was last saved
      And the current part names part 1 as the last published, part 2 as the next draft and the plan of its episode, open
      And "Dónde estamos" says who wrote it and whether it is older than the latest published branch
      And the open comments are counted by label, the pending proposals are counted, the health findings that affect the story are listed and what was planted and has not returned is named
      And the tree is capped at 150 branches and says so when it is longer

  @assumed
  Rule: "read_knowledge" gives who knows what from the roots' declarations and the order of the branches, with what only an unpublished draft makes known marked, and the continuity lens and the consistency check use it instead of comparing by hand

    @brief:ai-story-model @id:story-model-4
    Scenario: Who knows what is computed, and a draft is told from a published branch
      Given the secret "Las cartas" is known by Nora since part 1, published, and by Iris since part 2, a draft
      When an agent calls "read_knowledge" with the root, and with part 2
      Then Nora knows the secret and Iris knows it marked as only in a draft
      And the consistency check's prompt names "read_knowledge" and its run read it

  @assumed
  Rule: "list_roots" and "list_branches" answer with what the agent needs to choose what to read: a root's type, aliases, status, first and last appearance and appearances, and a branch's words, saved day, whether it is published and the plan of its episode

    @brief:ai-story-model @id:story-model-5
    Scenario: The listings carry what they need
      Given the roots "Nora" and "Las cartas" and the four branches of the work
      When an agent calls "list_roots" and "list_branches"
      Then every root has its type, aliases, appearances and the place of its first and last appearance
      And every branch has its words, its saved day, whether it is published and the plan of its episode

  @assumed
  Rule: "read_decisions" lists what the author accepted or rejected of comments and proposals, newest first and capped at 40, so the model does not propose again what they refused

    @brief:ai-story-model @id:story-model-7
    Scenario: The decisions come newest first and capped
      Given the journal holds 45 decisions
      When an agent calls "read_decisions"
      Then it gets 40 of them, the newest first, and the total and that it was truncated

  @assumed
  Rule: "read_craft_metrics" gives one part's numbers beside the author's baseline, the mean and spread over their earlier published parts

    @brief:ai-story-model @id:story-model-9
    Scenario: A part is read against the author's usual
      Given three parts are published and part 2 is a draft
      When an agent calls "read_craft_metrics" with part 2
      Then it gets the part's sentences, mean sentence length, flat stretches and repeated words, and the baseline over the published parts
      And a branch that is not of the publishable level is refused

  @assumed
  Rule: The lens "Pulir mi voz" exists only while that setting is on, compares a passage with the ideal voice and returns only "voz" comments with replacements the author decides, and a draft is shown the marked passages as examples only then

    @brief:ai-story-model @id:story-model-10
    Scenario: Polishing is offered only while it is on
      Given the author has not turned on "Pulir mi voz"
      When the author opens the work
      Then the review lenses do not include the polish lens and choosing it is refused
      When the author turns "Pulir mi voz" on and opens the work again
      Then the lens follows "Voz" in the list, its labels are only "voz", and a draft's prompt carries the marked passages

  @assumed
  Rule: "read_timeline" gives the story's events in story order with their in-story time, whether the order came from the author's words or their arrangement, and the parts that tell each one with drafts marked, capped at 60 events and summarised, and the continuity lens, the consistency check, the chat, the draft and the cycle close name it

    @brief:ai-story-model @id:story-model-11
    Scenario: The events are read in story time with where each came from
      Given the work uses the long-form narrative kit and holds the events "El apagon" (día 1) and "La regata" (día 3) placed by their words, "El naufragio" arranged by the author and "El pacto" placed by nothing
      And part 1 is published and tells "El apagon", and part 2 is a draft that tells "La regata" and "El apagon"
      When an agent calls "read_timeline"
      Then "El apagon" comes before "La regata", each says its place came from the author's words, "El naufragio" from the author's arrangement and "El pacto" from nothing yet
      And "El apagon" is told in a published part and a draft, and "La regata" is marked as told only in drafts
      And the answer counts the events by how they were placed, and a work with 70 events lists 60 of them and says it was truncated
      And the prompts of the consistency check, the chat, the draft and the cycle close name "read_timeline", its run read it, and reading it writes no file

  @assumed
  Rule: "read_story_state" lists the threads the story has left open, each with what it opened, where it was planted, how the author expects it to close and whether it was planted and has not returned, so every run sees what is still pending, and the cycle close may propose closing a thread or opening one for the author to decide

    @brief:ai-story-model @id:story-model-12
    Scenario: Every run sees the open threads and the close proposes about them
      Given the threads "El farol" (open, planted in published part 1) and "El mapa" (open, planted only in the draft) and "La deuda" (closed)
      When an agent calls "read_story_state"
      Then it lists "El farol" and "El mapa" with their state, what they open, where they were planted, whether the plant is in a draft and the expected close, and "La deuda" is not listed
      And a work with 15 open threads lists 12 of them and counts all 15
      And the cycle close's prompt asks for a proposal, through the close's own proposal path, to close a thread or to open one, and no file of the author changes until they accept it
