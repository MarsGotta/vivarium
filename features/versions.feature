Feature: Versions of a branch

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository at its root
    And the clock reads Wednesday 9 December 2026 at 22:30

  @assumed
  Rule: The engine groups what the author saved into versions after a long pause, when the work closes and when the app quits; a version holds exactly the saved files that changed, none of what Vivarium can rebuild under ".vivarium/" (its index, the tool server's address), and Vivarium shows nothing of git

    @brief:versions @id:versions-1
    Scenario: A pause of 5 minutes without typing records one automatic version
      Given part 2 is open in the editor and the space keeps versions
      When the author types "Las gaviotas seguían a las barcas." at the end of its last paragraph, it is saved, and the author types nothing for 5 minutes
      Then the engine records exactly one new version, of kind "Automática", holding "part-2.md" exactly as it was saved and no other file
      And that version holds none of what Vivarium can rebuild under ".vivarium/"
      And the screen shows no hash, no branch of the repository and no word "commit"

    @brief:versions @id:versions-2
    Scenario: Closing the work or quitting the app records what was saved and is in no version yet
      Given part 2 is open in the editor and the author typed "Nadie contestó." at the end of its last paragraph less than 5 minutes ago, and it is saved
      When the author closes the work
      Then the engine records one new version, of kind "Automática", holding "part-2.md" as it was saved
      When the author opens the work again, opens part 2, types "Se oyó el ferry." at the end of its last paragraph, it is saved, and the app quits
      Then the engine records one more version, of kind "Automática", holding "part-2.md" with that text
      And no earlier version is gone

  Rule: The Versions tab lists the open branch's versions, newest first, under "Ahora"; each one shows its day and time and its kind, and only versions that changed this branch's file are listed

    @brief:versions @id:versions-3
    Scenario: The Versions tab lists the versions that changed the open branch, newest first
      Given the versions that changed "part-2.md" are, from the oldest, "Antes de la migración" on 14 November, "Ciclo cerrado: capítulo 5, parte I" on 4 December, an automatic one today at 14:20 and "Propuesta aceptada · Norma" today at 15:02, and "part-2.md" changed today at 15:10
      And a version changed "part-1.md" today at 15:00 and no file of part 2
      When the author opens part 2
      Then the panel shows the tab "Versiones", "Versiones de esta rama" and "Automáticas al hacer una pausa larga, al aceptar una propuesta y al cerrar un ciclo."
      And under "Ahora" with "Hoy, 15:10" it lists, newest first, "Propuesta aceptada · Norma" with "Hoy, 15:02", "Automática" with "Hoy, 14:20", "Ciclo cerrado: capítulo 5, parte I" with "4 dic · con nombre" and "Antes de la migración" with "14 nov · con nombre"
      And it lists no version that changed only "part-1.md", and shows no hash, no branch of the repository and no word "commit"

  Rule: A version can be read without editing it, and recovering it writes its exact bytes through the store and records a new version without deleting any

    @brief:versions @id:versions-4
    Scenario: Choosing a version shows its text read-only and changes nothing
      Given part 2 is open in the editor with its versions listed in the panel, as in versions-3
      When the author chooses the version "Automática" of today at 14:20
      Then the editor's area shows that version's text with "Automática · hoy, 14:20", "· solo lectura", "Volver a ahora" and "Recuperar esta versión", and the note "Recuperar no borra nada: crea una versión nueva con este texto."
      And the editor's text and the bytes of "part-2.md" are what they were
      When the author presses "Volver a ahora"
      Then the editor shows the text of "part-2.md" again, editable, and the screen shows no "solo lectura"

    @brief:versions @id:versions-5
    Scenario: Recovering a version writes its bytes to the branch's file and records a new version
      Given part 2 is open in the editor with its versions listed in the panel, as in versions-3, and the latest version holds the bytes shown as "Ahora"
      And the author chose the version "Automática" of today at 14:20
      When the author presses "Recuperar esta versión"
      Then "part-2.md" holds exactly the bytes that version saved, written through the engine's store
      And the engine records one new version, of kind "Automática", holding those bytes
      And no earlier version is gone and the list of versions has one more row than it had
      And the editor shows the recovered text, editable, and the screen shows no "solo lectura"
      When the author types "Iris no dijo nada." at the end of the last paragraph, chooses the version "Antes de la migración" and presses "Recuperar esta versión" less than 2 seconds after typing
      Then the engine first saves what the author typed and records it as a version
      And "part-2.md" then holds exactly the bytes "Antes de la migración" saved
      And no earlier version is gone, and the version that holds the typed text is still listed

    @assumed @brief:versions @id:versions-8
    Scenario: Recovering while the current text is in no version keeps both texts as new versions
      Given part 2 is open in the editor with its versions listed in the panel, as in versions-3, and no version holds the bytes shown as "Ahora"
      When the author chooses the version "Automática" of today at 14:20 and presses "Recuperar esta versión"
      Then the engine first records the bytes shown as "Ahora" as an automatic version
      And "part-2.md" holds exactly the bytes from the selected version
      And the engine records the recovered bytes as another automatic version
      And no earlier version is gone and the list of versions has two more rows than it had

  @assumed
  Rule: A space that keeps no versions is left as it is: no repository is created, saving works as today and the Versions tab is not shown

    @brief:versions @id:versions-6
    Scenario: A space with no repository at its root keeps no versions
      Given the author space has no git repository at its root
      When the author opens part 2, types "Las gaviotas seguían a las barcas." at the end of its last paragraph and stops typing
      Then "part-2.md" holds that text 2 seconds later, as it does today
      And no ".git" is created in the space
      And the panel shows no tab "Versiones" and the screen shows no hash, no branch of the repository and no word "commit"

  Rule: A version is recorded under the author's own identity when their git configuration has one, and a version that cannot be recorded never blocks or changes saving and is retried at the next pause

    @brief:versions @id:versions-7
    Scenario: A version is recorded under the author's identity, or as Vivarium, and a failed version is retried
      Given part 2 is open in the editor and the space's git configuration sets the identity "Lía Montero <lia@example.invalid>"
      When the author types "Las gaviotas seguían a las barcas." at the end of its last paragraph, it is saved, and the author types nothing for 5 minutes
      Then the new version's author and committer are "Lía Montero <lia@example.invalid>"
      When the author types "Se oyó el ferry." at the end of its last paragraph, it is saved, and the repository cannot be written to when the pause ends
      Then "part-2.md" holds that text, no new version is recorded, and saving is neither blocked nor changed
      When the repository can be written to again and the author types nothing for another 5 minutes
      Then the engine records the version that holds "part-2.md" with that text
      Given a fresh copy of the space, with part 2 open in the editor, whose git configuration and author have no identity
      When the author types "Las gaviotas seguían a las barcas." at the end of its last paragraph, it is saved, and the author types nothing for 5 minutes
      Then the new version's author and committer are "Vivarium <vivarium@localhost>"

  @assumed
  Rule: Saved text is recorded on the branch that was checked out when it was saved, even if the branch switched before the pause, without ever moving the author's checked-out branch or touching her index or work tree; when that cannot be done safely nothing is recorded and Versiones says so calmly

    @brief:versions @id:versions-9
    Scenario: A branch switch between a save and the pause records the saved bytes on the branch of the save
      Given part 2 is open in the editor and the space keeps versions on the branch "main"
      When the author types "Las gaviotas seguían a las barcas." at the end of its last paragraph, and it is saved
      And the author, or another program, switches the space to a new branch "otra" before the pause ends
      And the author types nothing for 5 minutes
      Then the engine records one version holding "part-2.md" exactly as it was saved on the branch "main"
      And the branch "otra" is still checked out, still at the commit it was at, and her index and work tree are as she left them
      And the screen shows no hash, no branch of the repository and no word "commit"

    @brief:versions @id:versions-10
    Scenario: What cannot be recorded on its own branch without risk is recorded nowhere and Versiones says so
      Given part 2 is open in the editor and the author saved text on the branch "main"
      When "main" is deleted, or is checked out in another work tree of the repository, or the text was saved on a detached head and a branch is checked out now, before the pause ends
      Then no version is recorded for that text, no branch is created or moved, and the text stays in its file
      And the Versions tab shows "Una parte de lo que escribiste en otra rama no está en ninguna versión. Tu texto sigue en su archivo."
      When a version is recorded afterwards
      Then that line is gone

    @brief:versions @id:versions-11
    Scenario: A program that commits to the same branch while a version is recorded loses nothing
      Given part 2 is open in the editor and the author saved text on the branch "main"
      When another program commits to "main" while the engine records the version, with the branch checked out or not
      Then every commit of the other program is in the history of "main" and the saved text is in a version

    @brief:versions @id:versions-12
    Scenario: The pause counts from the last keystroke, not from the last save
      Given part 2 is open in the editor, the author saved text and 5 minutes have gone by since that save
      When the author types again before the next save, so that the editor tells the engine she is still typing
      Then no version is recorded until 5 minutes after her last keystroke
      And closing the work or quitting the app records what was saved at once
