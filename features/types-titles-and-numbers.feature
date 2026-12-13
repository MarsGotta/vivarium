Feature: A work's tree has no fixed levels: each branch has a type she picks, a free title and a number its type gives

  Owner decision 2026-12-12. Depth comes only from nesting. The kit suggests types and what goes inside what; the author
  mixes them, changes them for a work and adds her own. What the app does follows the type of a branch and its place
  among the others, never its depth.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater"

  @assumed
  Rule: A title is the author's own words, and the number a type gives is a quiet prefix to it

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-1
    Scenario: The navigator shows titles, with the number before them where the type numbers
      Given a chapter that holds a title, a chapter with none and an eve with a label of its own
      When she opens the work
      Then the first shows "7 · La noche del baile", the second "Capítulo 8" and the eve its own label, with no number
      And no file of the work changes

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-2
    Scenario: Renaming edits the title and the number stays
      When she renames a chapter "El faro"
      Then the row reads its number, then "El faro", and only that branch's name changes in its file

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-3
    Scenario: A published branch keeps the number it was published with
      Given a draft part is marked as published
      When the part before it is archived
      Then the published part still reads as it did, because its number was written with the mark

  @assumed
  Rule: Any branch can hold others, and a branch can go anywhere except into itself or what it holds

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-4
    Scenario: Adding inside a file turns it into a folder with its text unchanged
      When she adds a part inside a chapter that is a single file
      Then the chapter's text moves to "branch.md" in a folder of its name, byte for byte
      And its old identifier still leads to it

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-5
    Scenario: A chapter with its parts is dragged into another branch, and never into its own part
      When she drops a chapter on a part of another episode
      Then the part becomes a folder and the chapter goes inside it with its parts
      And dropping the chapter on its own part is refused

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-6
    Scenario: Changing the type changes one line of the file
      When she chooses «Tipo…» on a draft branch and picks another type or none
      Then only its "x-vivarium-level" line changes, and a published branch keeps its type

  @assumed
  Rule: What the app does follows the type

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-7
    Scenario: A published eve neither blocks the parts from moving nor shifts their numbers
      Given an episode with a published eve and a chapter with two parts
      When she moves the second part up
      Then the parts swap and read "Parte (I)" and "Parte (II)" in their new order

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-8
    Scenario: «Sigues en» never lands on an eve while a numbered unit is left
      Given the last published part is in episode 1 and episode 2 starts with an eve
      When she opens the work
      Then the thread to follow is the first part of episode 2 that is not published

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-9
    Scenario: The plan is the nearest branch around whose type holds one
      Given an episode and a chapter whose types both hold a plan
      When she prepares a part of that chapter
      Then Preparar shows the chapter's plan

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-10
    Scenario: A type of her own that is published is drafted, closed, calendared and numbered like any other
      Given the work adds a type "Poema" that is published and numbered across the work
      When she publishes a poem
      Then the file records the day and the number it had

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-11
    Scenario: The columns of the metrics are the branches whose type groups
      Given the work changes which type groups
      When she opens the metrics
      Then the columns are those branches, and with no group at all, the branch that holds each text

  @assumed
  Rule: A work's types are plain data and never write outside the work

    @brief:types-titles-and-numbers @id:types-titles-and-numbers-12
    Scenario: An identifier that could name a path is ignored
      Given the work's types file holds an identifier like "../evil", "a/b", an upper-case word or one over forty bytes
      When she opens the work and adds a branch
      Then those types are ignored, health says so calmly, and nothing is written outside the work
