Feature: Bringing in a folder asks about the files it cannot read and the files already in the tree
  The product owner decided on 2026-12-11 that everything the design canvas draws belongs to the first version
  (EstadosMigracion, «Archivo que no se puede leer» and «Conflicto con un archivo que ya existe»). Nothing of the
  author's is converted, replaced or left behind without their word, and every choice is kept in Vivarium's record of
  the migration so that a conversion that is resumed repeats it.

  Background:
    Given the author space "fixtures/legacy-tidewater-space", a git repository whose author identity is set, with no uncommitted changes
    And Claude Code is installed and reports, when asked, that it is signed in
    And its folder "tidewater/" holds "bible/13-chronology.docx", a file that is not Markdown, and "notes-loose.md", a Markdown file nothing recognizes

  Rule: A file that cannot be read waits for the author, who archives it as it is or leaves it where it is (E04)

    @brief:migration-decisions @id:migration-1
    Scenario: The plan names the file and asks, and nothing converts before the answer
      Given the author is at the plan
      Then the page shows «Un archivo no se puede leer» with "bible/13-chronology.docx no es Markdown. Puedes archivarlo tal cual y pasarlo a mano más tarde." and the buttons «Archivar tal cual» and «Omitir», as EstadosMigracion.dc.html draws them
      And the plan table lists "bible/13-chronology.docx" as «No se puede leer» made «Revisar a mano»
      And «notes-loose.md», which is Markdown, is not asked about and is archived as before
      When the author accepts every group of the proposal without answering
      Then «Aplicar la migración» stays disabled and no file of the space changed

    @brief:migration-decisions @id:migration-2
    Scenario: «Archivar tal cual» archives the file with its bytes
      Given the author accepted every group and pressed «Archivar tal cual» for the file
      When the author presses «Aplicar la migración»
      Then "archive/bible/13-chronology.docx" holds exactly the bytes the original had
      And the final report lists "bible/13-chronology.docx" as «archivado»

    @brief:migration-decisions @id:migration-3
    Scenario: «Omitir» leaves the file where it is
      Given the author accepted every group and pressed «Omitir» for the file
      When the author presses «Aplicar la migración»
      Then "bible/13-chronology.docx" is still where it was, byte for byte, and the archive does not hold it
      And the final report lists it as «sin tocar»

  Rule: A file already in the tree that the conversion would make otherwise is the author's to decide (E05, E10, E11)

    @brief:migration-decisions @id:migration-4
    Scenario: The author sees the conflict and both versions before deciding
      Given the folder already holds "roots/characters/nora-vance.md", a root of the tree saved in the history, that does not match the profile of the bible
      When the author is at the plan
      Then the page shows «Ya existe una raíz Nora Vance» with "roots/characters/nora-vance.md ya está en el árbol y no coincide con lo que trae la biblia." and the buttons «Ver las dos», «Quedarme con la que hay» and «Usar la de la biblia», as EstadosMigracion.dc.html draws them
      When the author presses «Ver las dos»
      Then the two versions are shown side by side and no file changed
      And «Aplicar la migración» stays disabled until the author decides

    @brief:migration-decisions @id:migration-5
    Scenario: «Quedarme con la que hay» keeps the root and archives the profile linked to it
      Given the author accepted every group and archived the file that cannot be read
      When the author presses «Quedarme con la que hay» and applies the migration
      Then "roots/characters/nora-vance.md" has the bytes it had
      And the profile of the bible is archived and "archive/index.md" links it to that root

    @brief:migration-decisions @id:migration-6
    Scenario: «Usar la de la biblia» replaces the root only after the version from before exists
      Given the author accepted every group and archived the file that cannot be read
      When the author presses «Usar la de la biblia» and applies the migration
      Then the history holds the version «Antes de traer «Tidewater»» with the root as it was
      And "roots/characters/nora-vance.md" is the root the profile makes and "archive/roots/characters/nora-vance.md" holds the old one, byte for byte
      When the author presses «Deshacer la migración»
      Then "roots/characters/nora-vance.md" has the bytes it had and no file of the space is missing or new

    @brief:migration-decisions @id:migration-7
    Scenario: A conversion cut off after the decisions repeats them when it is resumed
      Given the author chose «Usar la de la biblia» and Vivarium was stopped after three files
      When the author opens the space again and presses «Retomar donde se quedó»
      Then the migration ends with the root of the bible in place and the old one archived, as if it had not been cut

    @brief:migration-decisions @id:migration-8
    Scenario: A file the version from before cannot hold is not offered for replacing
      Given a file the space's rules ignore, so that no version holds it, would be overwritten by the conversion
      When the author applies the migration
      Then the conversion stops before it converts anything and says that a file is in the way, as before

    @brief:migration-decisions @id:migration-9
    Scenario: The states look as drawn in light and dark
      Given the artboard "EstadosMigracion" and its dark twin
      When the plan shows the file that cannot be read and the folder holds the root in the way
      Then the alert and the sheet have the boxes and computed styles of the drawing
