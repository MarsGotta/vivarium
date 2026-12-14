Feature: Check the connections, the dictation model and the index, and fix what can be fixed
  The project health says more than the work's files: whether an AI the author connected still answers, whether a
  dictation download stopped half way, and whether the index is up to date. It never keeps the author from writing.
  Each finding that can be put right has its button, and every fix goes through the store.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it

  Rule: Live findings

    @brief:project-health-live @id:project-health-live-1
    Scenario: A connection that stopped answering is a finding with the way back
      Given Claude Code answers with an error
      When the author opens Settings, on «Modelos y salud»
      Then the row «Claude Code no responde» is there with «Volver a conectar», and the row «Conexiones» is not
      When the author presses «Volver a conectar»
      Then Settings shows «Conexiones»

    @brief:project-health-live @id:project-health-live-2
    Scenario: Everything in order is drawn as the artboard draws it
      Given Claude and Codex are connected and the dictation model is downloaded
      Then the rows «Raíces bien formadas» ("Todas tienen su cabecera y su tipo."), «Conexiones» ("Claude Code responde · Codex con permiso vigente.") and «Dictado» ("Modelo descargado.") are drawn with a green dot

    @brief:project-health-live @id:project-health-live-3
    Scenario: A dictation download that stopped is a finding with «Descargar»
      Given the dictation download stopped half way
      Then the row "La descarga del modelo de dictado se cortó" offers «Descargar», which resumes it

    @brief:project-health-live @id:project-health-live-4
    Scenario: An index that no longer matches a changed branch is rebuilt from the files
      Given the index kept rows of a branch that was changed outside Vivarium
      Then the item "Vivarium tiene que volver a leer «Tidewater»; tu texto no cambia." offers «Reconstruir», in Ajustes and in the status bar's popover alike, and no row says the index is up to date at the same time
      When the author presses «Reconstruir»
      Then the stale rows are forgotten, the row leaves, and no file of the space changes

  Rule: Fixes

    @brief:project-health-live @id:project-health-live-5
    Scenario: A repeated alias stays in the root the author chooses and leaves the others
      Given «el muelle» is an alias of two roots
      When the author presses «Elegir» and then «Dejarlo en» the first root
      Then the alias entry is gone from the other root and no other byte of either file changed
      And the row leaves

    @brief:project-health-live @id:project-health-live-6
    Scenario: A work document that is gone comes back from the versions
      Given the work's "tone.md" was deleted and the space kept versions
      When the author presses «Recuperar de una versión»
      Then "tone.md" is back with the bytes of the newest version that had it
      And the row leaves

  Rule: One Salud, said the same wherever it is opened (REVISION2 S12–S14, S34)

    @brief:project-health-live @id:project-health-live-7
    Scenario: The status bar's popover and Ajustes say the same items of a tree, in plain words
      Given a tree with a note whose links lead nowhere, a repeated alias and a root whose header cannot be read
      When the author opens the status bar's popover and Ajustes › Modelos y salud
      Then both list the same items of that tree, made by the same rule: the note by its title («Notas de la cala»), the alias as "«X» es alias de A y de B.", the root by its name in words
      And no item shows a path or a file name, and every item's line ends with a period
      And the phrases a decision retired are not in Salud: they live in Cuaderno › Decisiones
