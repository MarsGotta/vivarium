Feature: Act on a branch from its row
  A row of the navigator opens a menu with the right button of the mouse or the Menu key, and a container row has a «+»
  of its own. The menu runs the same actions the title bar runs, names a branch, shows it in the Finder, and puts a
  branch that is not published away without deleting a byte of it.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository with no uncommitted changes
    And the work is open with every row of the tree out

  Rule: The menu of a branch offers what can be done to that branch, as MenusEscribir draws it

    @brief:branch-menu @id:branch-menu-1
    Scenario: The menu of a part that is still a draft
      When the author presses the right button on «Parte (II)» of chapter 5
      Then the menu offers «Abrir», «Nueva parte después» and «Renombrar…»
      And, after a line, «Pedir borrador», «Revisar» and «Marcar como publicada…»
      And, after another, «Mostrar en el Finder» and «Archivar…»
      And with no AI connected «Pedir borrador» and «Revisar» are unavailable and say they need one

    @brief:branch-menu @id:branch-menu-2
    Scenario: «Mostrar en el Finder» shows the file of that branch and writes nothing
      Given the menu of «Parte (II)» is open
      When the author chooses «Mostrar en el Finder»
      Then Vivarium asks the Mac to show the file of that part, as the engine resolves it, and no other
      And no file of the space changes

    @brief:branch-menu @id:branch-menu-3
    Scenario: A published part is not drafted, marked or archived from its menu
      When the author presses the right button on «Parte (I)» of chapter 5, which is published
      Then the menu has no «Pedir borrador» and no «Marcar como publicada…»
      And «Archivar…» is unavailable and says what is published is not archived
      And choosing it changes no file

    @brief:branch-menu @id:branch-menu-4
    Scenario: A container offers to add a sibling, rename, show and archive, and nothing else
      When the author presses the right button on «Capítulo 5»
      Then the menu offers «Abrir», «Nuevo capítulo después», «Renombrar…», «Mostrar en el Finder» and «Archivar…»
      And «Archivar…» is unavailable because a part inside it is published

    @brief:branch-menu @id:branch-menu-5
    Scenario: The menu opens from the keyboard too
      When the author focuses a row and presses the Menu key, or Shift and F10
      Then the same menu opens under the row, its first entry has the focus, and Escape closes it and gives the focus back

  Rule: A branch can have a name of its own, shown under its label

    @brief:branch-menu @id:branch-rename-1
    Scenario: «Renombrar…» writes the name into the branch's front matter and nothing else
      When the author chooses «Renombrar…» on «Parte (II)», types «El muelle» and presses «Renombrar»
      Then the row still reads «Parte (II)» and shows «El muelle» under it
      And the file has «x-vivarium-name» with that name, and its body is the same bytes as before
      And the title the branch already had is untouched

    @brief:branch-menu @id:branch-rename-2
    Scenario: An empty name takes the name away
      Given «Parte (II)» was named «El muelle»
      When the author renames it with the field empty
      Then the row shows only «Parte (II)» and the file has no «x-vivarium-name»

  Rule: A branch that is not published can be archived and brought back

    @brief:branch-menu @id:branch-archive-1
    Scenario: Archiving asks first, keeps the file where it is and leaves the tree
      When the author chooses «Archivar…» on «Parte (II)» and confirms
      Then the file stays in its folder with «status: deprecated» and the day it was archived, and its prose is the same bytes
      And the navigator no longer lists it, and says «Parte (II) archivada» with «Deshacer»
      And a row «Archivadas» at the foot of the tree lists it with «Desarchivar»

    @brief:branch-menu @id:branch-archive-2
    Scenario: «Desarchivar» brings it back as a draft, last among its siblings
      Given «Parte (II)» is archived
      When the author presses «Desarchivar» on it
      Then it is in the tree again as a draft, the file has no «x-vivarium-archived», and the row «Archivadas» is gone

    @brief:branch-menu @id:branch-archive-3
    Scenario: Archiving a part numbers the ones after it again
      Given chapter 5 has a third part after «Parte (II)»
      When the author archives «Parte (II)»
      Then the third part is «Parte (II)», and its file says order 2

  Rule: A container row has a «+» of its own

    @brief:branch-menu @id:row-add-1
    Scenario: The «+» shows on hover and adds the branch the kit puts inside
      When the pointer is over «Capítulo 5»
      Then a «+» shows at the end of the row, in place of its status, named «Añadir parte en Capítulo 5»
      When the author presses it
      Then a new part is created inside chapter 5 and open to write in, and no row of a part has a «+»

  Rule: What the author sees matches the design canvas, light and dark

    @brief:branch-menu @id:branch-menu-6
    Scenario: The menu of a branch is MenusEscribir's «Menú contextual de una rama»
      When the right-button menu of «Parte (II)» is open in the light and in the dark appearance at 1440×900
      Then its size, padding, radius, type and colors, and those of each entry and line, are the drawing's

    @brief:branch-menu @id:row-add-2
    Scenario: The «+» of a container row is the hovered row of EstadosNavegador
      When the «+» of «Capítulo 5» is shown, in the light and in the dark appearance
      Then it is 20 by 20 with a 14-point icon, 8 points from the end of the row, with the drawing's radius and color
