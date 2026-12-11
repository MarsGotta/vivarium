Feature: Show what the author keeps in the Finder
  Everything belongs to the author: their folder holds plain Markdown. Vivarium shows a file or a folder in the Finder,
  or opens it in the program the Mac assigns, and takes the author to a page of System Settings. The engine resolves
  every path from an identifier; the interface never builds one, and nothing is written.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository with no uncommitted changes

  Rule: «Mostrar en el Finder» in Settings, under Espacio de autoría, shows the author space's folder

    @brief:reveal-in-finder @id:reveal-in-finder-1
    Scenario: The Carpeta line of the author space offers «Mostrar en el Finder»
      Given the author opens Settings, on «Espacio de autoría»
      Then the Carpeta line shows the folder with "~" for the home folder and the quiet button «Mostrar en el Finder», as the artboard draws it
      When the author presses «Mostrar en el Finder»
      Then Vivarium asks the Mac to show the author space's own folder, the one the engine holds, and no other
      And no file of the space changes

    @brief:reveal-in-finder @id:reveal-in-finder-2
    Scenario: A folder that is no longer there says so and creates nothing
      Given the author opens Settings, on «Espacio de autoría»
      And the author space's folder was removed while the app was open
      When the author presses «Mostrar en el Finder»
      Then the line says "Esa carpeta ya no está en tu Mac." and the Mac is asked for nothing
      And no folder is created

  Rule: The engine resolves what to show from identifiers inside the space, and refuses the rest

    @brief:reveal-in-finder @id:reveal-in-finder-3
    Scenario: A target is the space, a work, a branch or document of a work, or a root of a work
      When the interface asks to show each of them by identifier
      Then the engine resolves each to its path inside the author space, and only to a path that exists

    @brief:reveal-in-finder @id:reveal-in-finder-4
    Scenario: An identifier that leaves the work, or names what is gone, is not found
      When the interface asks to show "../outside.md", a branch that was deleted, a root outside "roots", or a work that does not exist
      Then the engine answers "not found" and the Mac is asked for nothing
