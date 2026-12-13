Feature: Writing the next part

  Background:
    Given a prepared author space at "fixtures/tidewater-space" that holds "vivarium.yml" at its root
    And its work "tidewater" is an OKF package whose "index.md" has okf_version "0.3" and title "Tidewater"
    And every branch file has front matter with type "Branch" and its level in "x-vivarium-level", and the kit "long-form narrative" defines the levels episode, chapter and part with the labels "Episodio", "Capítulo" and "Parte"
    And "tidewater/branches/ep3-harvest-festival" holds "branch.md" of level episode and the folder "ch-05-iris"
    And "ch-05-iris" holds "branch.md" of level chapter, "part-1.md" of level part with status stable and "part-2.md" of level part with status draft
    And the space is a git repository with no uncommitted changes

  @assumed
  Rule: Vivarium opens a folder as an author space only when "vivarium.yml" is at its root, and lists every OKF work in it

    @brief:write-next-part @id:writing-1
    Scenario: A prepared space opens and lists its work
      When the author opens "fixtures/tidewater-space" in Vivarium
      Then the library lists the work "Tidewater"
      And no file in the space has changed

    @brief:write-next-part @id:writing-2
    Scenario: A folder without vivarium.yml is not opened
      Given a folder "plain-notes" that holds "notes.md" and no "vivarium.yml"
      When the author opens "plain-notes" in Vivarium
      Then Vivarium says the folder is not a Vivarium space
      And no file or folder is created inside "plain-notes"

  @assumed
  Rule: The navigator shows the work's branches nested by level with the kit's labels, ordered by "x-vivarium-order" and then by file name, each branch of the deepest level with its status, and counts as a branch only a file whose front matter has type "Branch" and a level the kit defines

    @brief:write-next-part @id:writing-3
    Scenario: The branches of Tidewater appear in order with their status
      Given "tidewater/branches/ep3-harvest-festival/ch-04-low-tide" holds "branch.md" of level chapter and four branches of level part, "part-1.md" to "part-4.md"
      And "ch-05-iris" also holds "notes.md", which has no front matter
      When the author opens the work "Tidewater"
      Then the navigator shows episode 3, inside it chapter 4 with its four parts followed by chapter 5, and inside chapter 5 only part 1 marked published followed by part 2 marked draft
      And the navigator has no entry for "notes.md"
      And opening part 2 shows its prose in the editor and none of its front matter

  Rule: When the author stops writing for a few seconds, the text is saved to its Markdown file, with no save button

    @brief:write-next-part @id:writing-4
    Scenario: A pause saves what was typed
      Given part 2 is open in the editor
      When the author types "Las gaviotas seguían a las barcas." at the end of its last paragraph and stops typing for 2 seconds
      Then "part-2.md" ends that paragraph with "Las gaviotas seguían a las barcas."
      And the screen offers no save button

  @assumed
  Rule: The pause that saves is 2 seconds without typing, and closing the work saves anything still unsaved

    @brief:write-next-part @id:writing-5
    Scenario: Closing the work saves the last words at once
      Given part 2 is open and the author typed "Nadie contestó." less than 2 seconds ago
      When the author closes the work
      Then "part-2.md" holds "Nadie contestó."

  @property
  Rule: Opening a branch and leaving it without an edit changes no byte of its file

    @brief:write-next-part @id:writing-6
    Scenario: Each file of the round-trip corpus survives an open and close untouched
      Given the space holds the round-trip corpus, whose parts include a paragraph that starts with "No." and one that starts with "Ya.", em-dash dialogue, «» quotes, opening ¿ and ¡, "R&D", "<etiqueta-x>" and "snake_case" in prose, a footnote, a "* * *" scene break, a hard-wrapped paragraph, decomposed accents, CRLF line endings, a file without a final newline and a file with a byte order mark
      When the author opens each branch of the corpus, waits 3 seconds and closes it
      Then every file of the corpus is byte for byte as it was
      And git reports no change in the space

  @property
  Rule: Editing one paragraph changes only that paragraph's bytes, and the front matter never changes when the prose does

    @brief:write-next-part @id:writing-7
    Scenario: One edit touches one paragraph
      Given a corpus part with five paragraphs and front matter
      When the author adds the word "despacio" to its third paragraph and stops typing for 2 seconds
      Then the only difference in the file is that word inside the third paragraph
      And the front matter, the other four paragraphs and the line endings are byte for byte as they were

  @assumed
  Rule: A block the editor cannot model (a scene break, a footnote definition, HTML) is shown read-only and kept exactly as it was; headings, lists, quotes, tables and code are no longer in this group, owner decision of 2026-12-12

    @brief:write-next-part @id:writing-8
    Scenario: A scene break and a footnote survive an edit next to them
      Given part 2 holds a "* * *" scene break and a footnote definition "[^1]: Fue en noviembre."
      When the author edits the paragraph just before the scene break and stops typing for 2 seconds
      Then the scene break and the footnote definition are byte for byte as they were
      And the editor shows both as blocks the author cannot type into

  @assumed
  Rule: Adding a branch inside another creates "<level>-<n>.md", with the level's identifier from the kit and the next number among that branch's own children of that level, front matter with type Branch, its level, a title, status draft and its order, and an empty body

    @brief:write-next-part @id:writing-9
    Scenario: The next part is added after part 2
      Given "tidewater/branches/ep3-harvest-festival/ch-04-low-tide" holds "branch.md" of level chapter and four branches of level part, "part-1.md" to "part-4.md"
      And "ch-05-iris" also holds "notes.md", which has no front matter
      When the author adds a part to chapter 5 from the navigator
      Then "ch-05-iris" holds one new file, "part-3.md", with type "Branch", "x-vivarium-level" part, status "draft" and "x-vivarium-order" 3, and no prose
      And the navigator shows part 3 after part 2, marked draft
      And part 3 is open in the editor, ready to write

  @assumed
  Rule: Adding a branch never overwrites a file already there: when "<level>-<n>.md" is taken by a file that is not a branch, the new branch takes the next free number

    @brief:write-next-part @id:writing-17
    Scenario: A name taken by a file that is not a branch is left alone
      Given "ch-05-iris" also holds "part-3.md", which has no front matter and only the line "Ideas para la parte tres."
      When the author adds a part to chapter 5 from the navigator
      Then "part-3.md" is byte for byte as it was
      And "ch-05-iris" holds one new file, "part-4.md", with type "Branch", "x-vivarium-level" part, status "draft" and "x-vivarium-order" 3, and no prose
      And the navigator shows the new part after part 2, marked draft, and has no entry for "part-3.md"

  Rule: When a file changes outside Vivarium, Vivarium reloads it and never overwrites the outside change

    @brief:write-next-part @id:writing-10
    Scenario: An outside edit with nothing unsaved is reloaded
      Given part 2 is open with everything saved
      When another program replaces the last paragraph of "part-2.md" with "La marea subía."
      Then within 2 seconds the editor shows "La marea subía." as the last paragraph
      And "part-2.md" holds exactly what the other program wrote

    @brief:write-next-part @id:writing-11
    Scenario: An outside edit while text is unsaved asks which version to keep
      Given part 2 is open and the author typed "Theo no dijo nada." less than 2 seconds ago
      When another program writes "La marea subía." into "part-2.md" before Vivarium saves
      Then "part-2.md" still holds what the other program wrote
      And Vivarium asks the author which version to keep, showing both
      And the author's unsaved text stays in the editor until they choose

    @brief:write-next-part @id:writing-12
    Scenario: Keeping the author's version replaces the outside one only after the choice
      Given Vivarium is asking which version of part 2 to keep
      When the author chooses their own version
      Then "part-2.md" holds "Theo no dijo nada." and not "La marea subía."

  @assumed
  Rule: When a save fails, the text stays in the editor, the status bar says it is not saved, and the next pause after the folder becomes writable saves it to the same file

    @brief:write-next-part @id:writing-13
    Scenario: A read-only folder keeps the text and saves it later
      Given part 2 is open and the folder "ch-05-iris" has been made read-only
      When the author types "Se oyó el ferry." and stops typing for 2 seconds
      Then the status bar says part 2 is not saved
      And the editor still shows "Se oyó el ferry."
      And "part-2.md" is byte for byte as it was

    @brief:write-next-part @id:writing-16
    Scenario: The next pause after the folder is writable again saves to the same file
      Given the status bar says part 2 is not saved and the editor shows "Se oyó el ferry."
      And the folder "ch-05-iris" is writable again
      When the author types "Luego, nada." and stops typing for 2 seconds
      Then "part-2.md" holds "Se oyó el ferry." and "Luego, nada."
      And "ch-05-iris" holds exactly "branch.md", "part-1.md" and "part-2.md"

  Rule: Vivarium writes nothing in the author space except the parts the author edits or adds

    @brief:write-next-part @id:writing-14
    Scenario: A writing session leaves only the author's changes
      Given no AI is connected
      When the author opens Tidewater, adds a part to chapter 5, writes the paragraph "El faro seguía apagado." in it, closes the work and opens it again at part 3
      Then the editor shows part 3 with exactly one paragraph, "El faro seguía apagado."
      And the prose of "part-3.md" after its front matter is exactly that paragraph
      And "git status --porcelain --untracked-files=all --ignored" run in the space prints the lines it printed before the session plus exactly one, "?? tidewater/branches/ep3-harvest-festival/ch-05-iris/part-3.md"

  Rule: The workspace matches the design canvas exactly

    @brief:write-next-part @id:writing-15
    Scenario: Writing without AI looks as drawn, in light and dark
      Given no AI is connected
      When the author opens part 2 of Tidewater
      Then every element on screen matches its drawing in "design/canvas/SinIA.dc.html" and "design/canvas/OscuroSinIA.dc.html" in layout, spacing, sizes, type, colors, icons and copy

    @brief:write-next-part @id:writing-19
    Scenario: The regions and the text measure as drawn in light appearance
      Given no AI is connected, macOS uses the light appearance and the window is 1440 by 900 points
      When the author opens part 2 of Tidewater
      Then the title bar is 52 points tall, the row below it 816 and the status bar 32
      And the navigator, the editor and the panel are as wide as in the artboard rendered at 1440 by 900, within 1 point
      And the editor's text column is 640 points wide and starts 56 points below the top of the editor
      And the title "Parte (II)" is set in Literata at 30 points on a 40-point line with weight 500, and the prose in Literata at 18 points with a line height of 1.7
      And the editor's background is #FDFDFB, the navigator's and the panel's #F3F2EE, the prose #1E201C and the status bar's text #555950 at 12 points

    @brief:write-next-part @id:writing-20
    Scenario: The regions and the text measure as drawn in dark appearance
      Given no AI is connected, macOS uses the dark appearance and the window is 1440 by 900 points
      When the author opens part 2 of Tidewater
      Then every size and font is as in the light appearance
      And the editor's background is #161714, the navigator's and the panel's #1B1C19, the prose #E6E5DD and the status bar's text #B6B7AD

  @assumed
  Rule: Until a change brings a feature, the controls drawn for it are not shown; each region keeps its drawn size, and each branch is labelled with its kit label and number as drawn

    @brief:write-next-part @id:writing-18
    Scenario: Only what works is shown, with the drawn copy
      Given no AI is connected
      When the author opens part 2 of Tidewater
      Then the title bar shows the window controls and "Tidewater / Episodio 3 · Capítulo 5 · Parte (II)", and nothing else
      And the navigator shows the tab "Ramas" with the heading "Episodios, capítulos y partes", its help, the button "Añadir rama", and the rows "Episodio 3", "Capítulo 5", "Parte (I)" with "publicada" and "Parte (II)" with "borrador"
      And the editor shows the title "Parte (II)" with the badge "Borrador" above the prose
      And the panel shows the tab "Chat" with "El chat necesita una IA" and "Conecta Claude o Codex para idear, revisar y pedir borradores. Todo lo demás funciona igual."
      And the status bar shows "Guardado" and "Sin IA conectada"
      And the screen shows none of "Mapa", "Métricas", "Revisar", "Comprobar", "Marcar como publicada", "Semilla", "Tono", "Escaleta", "Dónde estamos", "Raíces", "Tu voz", "Guía de práctica", "Ajustes", "Comentarios", "Versiones", "Conectar una IA", "Dictar", the spelling count, the project health, the selection toolbar, or any underline in the prose
