Feature: Canon, queryable by who said what to whom

  A derivative work (fan fiction, an adaptation, a continuation) and a work built on research sources need the
  source's words to hand. Canon documents live in the work's "canon/" folder, in Markdown with a stable anchor on
  every line, and stay on the author's computer.

  Background:
    Given the author space is a git repository with no uncommitted changes
    And the work "Tidewater" has the characters "Nora Vance" (alias "Nora") and "Iris Calloway" (alias "Iris")
    And the folder "canon/" holds the document "La noche de las luces" made of an HTML transcript

  @assumed
  # Orchestrator choice under the owner decision of 2026-12-12: canon documents live in the work's "canon/" folder, local only.
  Scenario: canon-1 Import a transcript as a canon document and keep the original as it came
    When the author imports an HTML page or a text in Canon
    Then "canon/" holds a Markdown document with front matter, a heading for each episode and scene with an anchor, and each line as a paragraph ending in its own anchor
    And the original is kept byte for byte in "canon/originals/" and named in the document's front matter
    And a line marked «NOMBRE:» or «NOMBRE → OTRO:» says who speaks and to whom, and no other line is attributed
    And no other file of the work changed, and the versions Vivarium makes leave canon out

  Scenario: canon-2 Search who said what to whom and where
    When the author asks in Canon who says it, to whom, what it says or where, in any combination
    Then each line that answers is listed with its words, who speaks, to whom, the document, the episode and the scene
    And names and words match without regard to case or accents, and a name matches as whole words
    And the author can open the line in its document

  Scenario: canon-3 Correct who speaks a line, and only that line changes
    When the author sets, changes or removes who speaks a line and to whom
    Then the line in the document says it and nothing else in the file changes, through the store
    And the line keeps its anchor

  @assumed
  # Orchestrator choice under the owner decision of 2026-12-12: the AI proposes and the author confirms in the canon view.
  Scenario: canon-4 The AI proposes who speaks the lines nobody marks and the author confirms
    Given a document has lines no transcript marks
    When the author asks the AI to attribute them
    Then each proposal waits beside its line with the evidence, and the document is unchanged
    And a proposal about a line the document does not have, or one that names nobody, is not kept
    When the author confirms a proposal, the line says it; when the author leaves it aside, the line stays as it was

  Scenario: canon-5 A root links to its canon lines
    Given "Nora Vance" speaks or is spoken to in the canon
    When the author opens her root
    Then the root offers «Canon · N líneas», and pressing it opens Canon with her lines
    And a root with no canon lines offers nothing

  Scenario: canon-6 Every editorial run can read canon and is told to check it first
    Then the tools "search_canon" and "read_canon" read the canon without writing anything and answer only about documents of the work
    And an id or name that is absolute, holds ".." or leaves the "canon/" folder is refused
    And the continuity lens, the consistency check, the chat, the drafts and the close name them and say to check canon before asserting it, never to fill an unknown speaker from memory

  @assumed
  # Orchestrator choice under the owner decision of 2026-12-12: the transcripts of a real folder are offered as canon.
  Scenario: canon-7 A transcript in a folder being brought in is offered as canon
    Given a folder being brought in holds an HTML page or a text that Vivarium cannot read as Markdown
    Then it offers «Archivar y hacer canon» beside «Archivar tal cual»
    When the author chooses it
    Then the original is archived byte for byte and a canon document is made of it, and going back removes the document

  # Decided on 13 December: the December proposal (page 8, PropCanon) wins over the earlier boards, and it sets a transcript in the interface face.
  Scenario: canon-8 Match the canvas's visual language
    Then Canon uses the canvas's paper, type and surfaces in light and dark, as PropCanon draws them: a transcript's lines in the interface face at 14 px and the episode's heading in the prose face
    And every text keeps the 4.5:1 contrast

  @assumed
  # Orchestrator choice under the owner report of 2026-12-12: a long transcript could not be scrolled, the open document was not marked and the left column was cut.
  Scenario: canon-9 A long transcript scrolls on its own and the document list is whole
    Given a canon document of more than 1,300 lines is open
    Then only the lines scroll, while the search bar and the document header stay in place, and the author can reach any line, such as line 1,000
    And the lines use the width the window gives them, up to a readable maximum, and are drawn in steps so that scrolling stays smooth
    And the open document is marked in the list the way the navigator marks its selected row
    And no text of the document list is cut at its edges
