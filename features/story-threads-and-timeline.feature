Feature: Open threads and the story's timeline

  Scenario: threads-1 Keep the threads the story opens as roots
    When the author creates a thread called "El mapa"
    Then it is a root of the type Hilo in the navigator, with what it opens, where it is planted, how it should close and its state
    And the map and the metrics list it like any other root

  Scenario: threads-2 See what the story has opened and not closed
    Given a thread is open and is named in only one chapter, with later chapters to come
    When the author looks at the timeline or at the metrics
    Then the thread is marked as waiting
    And the open threads are available to the AI with where each was planted and how it should close

  Scenario: threads-3 A closed thread ends where it is last named
    Given a thread is closed and named in two parts
    Then the timeline draws it from the first part to the last, and an open one runs on to the end of the telling

  Scenario: timeline-1 Read an event's words as a place in the story
    Given events say "día 3 · noche" and "otoño del año 2"
    Then the engine orders them in story order whatever order the parts tell them in
    And an event whose words it cannot read is not placed by guessing

  Scenario: timeline-2 See the story's order against the telling
    When the author opens Cronología
    Then the events are on one axis in story order and the parts below it in the order they are told
    And a line joins each event to the parts that tell it, so a flashback crosses the others
    And each event links to its root and to the parts that mention it

  Scenario: timeline-3 See threads as spans
    Then each thread is a span from its first part to the part where it closes
    And an open thread has no end and says so calmly, and an abandoned one ends where it was last named

  Scenario: timeline-4 Arrange an event whose words do not place it
    Given an event's words do not read as a time
    When the author moves it before another event, by dragging or with the keyboard
    Then its order is written in its own file, through the store, and nothing else in the file changes
    And an event the words place cannot be moved

  Scenario: timeline-5 Filter the timeline by chapter
    When the author chooses a chapter
    Then only the events told in it and its parts are drawn

  Scenario: timeline-6 Look at drafts and published parts apart
    Then a part that is not published is drawn as a draft, and a published one as firm

  Scenario: timeline-7 Use the timeline without writing author files
    When the author opens Cronología and browses its chapters
    Then the author's files are byte-identical

  Scenario: timeline-8 Match the canvas's visual language
    Then Cronología uses the canvas's tokens, fonts and surfaces in light and dark

  @assumed
  Scenario: timeline-9 A work with no in-story dates yet says what Cronología will show and how to fill it
    Given a work whose events and scenes have no in-story date
    When the author opens Cronología
    Then the story track says it will show what happens and when, in order
    And it names the three ways to fill it: dates on scenes from the scene popover, events with «Cuándo», and dates written in the text
    And the action «Abrir las escenas de la parte actual» opens the current part
    And the author's files are byte-identical

  Scenario: timeline-10 An episode's «Cuándo.» is read where the Escaleta names it
    Given the outline has a section under a heading that names a part the way the Escaleta reads it («1 (II)»), with a «Cuándo.» line
    And a branch with no «Cuándo.» of its own
    When the author looks at the timeline
    Then the part takes the days of that line
    And a heading that only holds the part's label is still read when no heading names it the way the Escaleta does
    And the Escaleta's own station reads a «Cuándo.» line that is not the first paragraph of its section

