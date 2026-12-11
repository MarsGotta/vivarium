Feature: Put «Dónde estamos» away, and keep both versions when a file changes outside
  Hiding the section is a choice for the moment and is written nowhere. When another program changes the branch that is
  open, the other program's text and the author's text both end in a version of the space, whichever the author keeps.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository with no uncommitted changes

  Rule: «Dónde estamos» can be hidden for the work that is open

    @brief:resume-dismiss @id:resume-dismiss-1
    Scenario: «Ocultar» puts the section away and leaves the offer to follow the thread
      Given the work opens with «Dónde estamos» and the offer «Seguir en la parte (II)»
      When the author presses «Ocultar»
      Then «Dónde estamos» is gone and the offer to follow stays
      And no file changed

    @brief:resume-dismiss @id:resume-dismiss-2
    Scenario: The next time the work opens, «Dónde estamos» is shown again
      Given the author hid «Dónde estamos» and went back to the library
      When the author opens the work again
      Then «Dónde estamos» is shown

  Rule: Both versions are kept when another program changes the open branch

    @brief:outside-keeps-both @id:outside-both-1
    Scenario: The other program's text is put in a version before anything reloads it
      Given «Parte (II)» is open with nothing unsaved
      When another program rewrites its file
      Then the space's history has a version called «Cambio hecho fuera de Vivarium» holding that text
      And the file is what the other program wrote, and the editor shows it

    @brief:outside-keeps-both @id:outside-both-2
    Scenario: With text typed and not saved, the question says both are kept and the typed text is in a version
      Given «Parte (II)» is open, and the author has typed a line that is not saved
      When another program rewrites the file
      Then the question says «Las dos versiones se guardan; elige con cuál sigues.»
      And the space's history has «Cambio hecho fuera de Vivarium» and «Tu texto sin guardar», and the file is still what the other program wrote
      When the author keeps their own text
      Then the file holds the typed text, and the other program's text is still in its version
