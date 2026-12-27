Feature: Settings: which model does each task, how the text looks, the author space, and a usage limit that stops nothing
  Settings keeps its choices in the space's own settings, written through the store. Every section drawn
  for what works is there: the connections, the models and the health of the trees, dictation, spelling,
  the appearance and the author space.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository with no uncommitted changes

  Rule: Each task has a model and an effort, kept in one place, Claude by default, and only connected models are offered

    @brief:settings-and-usage-limit @id:settings-1
    Scenario: Settings shows which model does each task (P15; «Una sola fuente», 13 December)
      Given Claude is connected and Codex is not installed
      When the author opens Settings and chooses "Modelos y salud"
      Then «Qué modelo hace cada tarea» lists "Chat", "Borrador", "Revisión", "Consistencia", "Cierre de ciclo", "Migración", "Comprobar quién está" and "Tareas de fondo", one row each with its model and its effort, as Ajustes.dc.html draws them
      And every task is on its default, which runs Claude
      And each task offers Claude and its models, and nothing of Codex
      And there is no other section with the models of the tasks
      And "Modelos y salud" also holds the second reading and "Salud del proyecto", the checks of every tree, as Ajustes.dc.html draws them
      And the sections shown are "Conexiones", "Modelos y salud", "Dictado", "Ortografía", "Apariencia" and "Espacio de autoría", with their panels as AjustesSecciones.dc.html and its dark twin draw them, in the light and dark appearances
      And "Conexiones" lists Claude, Codex once it is installed, and the local dictation model
      And nothing is drawn for Codex while it is not installed

    @brief:settings-and-usage-limit @id:settings-2
    Scenario: With Codex connected, consistency goes to Codex by default and the choice is kept through the store (P15)
      Given Claude and Codex are both connected
      When the author opens Settings and chooses "Modelos y salud"
      Then every task is on its default, and the default of "Consistencia" is Codex
      And every task offers Codex, "Cierre de ciclo" and "Migración" too (owner decision of 2026-12-24)
      When the author chooses Codex for "Revisión"
      Then the space's agent settings hold "review": {"model": "codex"} under "models", written through the store, the file every run reads
      And every other byte of the space is as it was
      And after reopening the app "Revisión" still shows Codex
      But when Codex is no longer connected, a task whose saved model is Codex shows Claude
      And the models a space kept in ".vivarium/space.json" before move to its agent settings once, where they name none, and the runs keep them

  Rule: Every agent run uses the model chosen for its task

    @brief:settings-and-usage-limit @id:settings-3
    Scenario: A review, a chat, a discussion and a close run with the model of their task (P15)
      Given Claude is connected
      When the author reviews a part, asks the chat, discusses a comment and closes a cycle
      Then each run starts Claude Code, the model chosen for its task
      Given Codex is connected and the space's settings hold Codex for "Revisión" and for "Chat"
      When the author starts a review and asks the chat
      Then the review runs with Codex through the same run the consistency check uses, and starts no Claude Code
      And the chat runs with Codex too, read-only and through Vivarium's tools only (owner decision of 2026-12-11)
      And no file of the work is written by either

  Rule: The text's font, width and size apply to the editor at once

    @brief:settings-and-usage-limit @id:settings-4
    Scenario: Choose the font, width and size of the text (P15)
      Given part 2 of chapter 5 is open in the main window
      When the author chooses "Georgia" and "Ancho" and moves the size to 110 % in the Apariencia section of Settings
      Then the editor's text shows in Georgia at 20 points in a column that is wider in the same proportion, at once, without reopening the part
      And the space's settings file holds the choice under "text", written through the store
      And the part's file is as it was
      And after reopening the app the editor shows the same choice and Settings marks it
      And with no choice the text is Literata, "Medio" and 100 %, 18 points in a part, as the artboard draws

  # The author, 27 December: a slider in place of three fixed sizes, and it enlarges only what is read and written.
  Rule: The size is a zoom, from 80 % to 200 %, of everything the author reads and writes, and of nothing else

    @brief:settings-and-usage-limit @id:settings-10
    Scenario: The size enlarges the text of every page, and leaves the menus and the panels as they are
      Given a part, a root and a note of the work, read at 100 %
      When the author moves the size to 150 %, and then to 80 %
      Then the text and the title of the part, the root, the note and focus mode, and the fields of the root, grow and shrink in the same proportion
      And the lateral, the panel and the status bar keep their size

    @brief:settings-and-usage-limit @id:settings-11
    Scenario: A size that could not be kept
      Given the space's settings cannot be written
      When the author moves the size to 140 %
      Then Settings says it could not be kept, and the slider goes back to 100 %
      And the next size the author chooses is kept once the settings can be written

  Rule: The author space folder is shown and can be changed without moving files

    @brief:settings-and-usage-limit @id:settings-5
    Scenario: Show the folder and open another space (P15)
      When the author opens the "Espacio de autoría" section of Settings
      Then it shows the folder of the space, with the home folder written as "~"
      When the author chooses "Elegir otra carpeta…" and picks another author space
      Then the app opens that space the way the first launch picks one, in every window
      And the app remembers it, where the first launch keeps the author space
      And no file of either space is moved, copied, created or changed
      When the author picks a folder that is not an author space
      Then nothing is opened or created, a calm line says so, and the space they were in stays open

  Rule: A usage limit stops the review and keeps what it made

    @brief:settings-and-usage-limit @id:settings-6
    Scenario: Claude reports its usage limit during a review (E06)
      Given a review is running with Claude and has created a comment
      When Claude answers that the usage limit was reached
      Then the review stops and the comment already created stays, anchored in the text
      And a calm notice names the lens it stopped in and how many comments stay, as EstadosRevision.dc.html draws it
      And when Claude said when the limit is lifted and Codex is not connected, the notice says "Se renueva a las" that time, with no countdown
      And when Codex is connected, the notice offers "Seguir con Codex" beside "Más tarde"
      And choosing "Seguir con Codex" starts the unfinished lenses with Codex and keeps the comments
      And a Codex that is not connected is never offered
