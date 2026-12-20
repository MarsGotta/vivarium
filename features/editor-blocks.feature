Feature: The editor edits every block it can model, with live preview and a slash menu

  Background:
    Given a prepared author space at "fixtures/tidewater-space" that holds "vivarium.yml" at its root
    And the work "tidewater" has the part "part-2.md" of level part, which the author opens

  @assumed
  Rule: The editor edits every Markdown block kind it can model (ATX headings, bullet, ordered and task lists, quotes, GFM tables, fenced code) and shows each formatted, never as raw syntax; owner decision of 2026-12-12, which replaces the v1 rule that only paragraphs are editable

    @brief:editor-blocks @id:editor-blocks-1
    Scenario: Typing "# " makes a heading and the file keeps plain Markdown
      Given part 2 is open and the cursor is in a new empty line at its end
      When the author types "# Un título" and stops typing for 2 seconds
      Then the editor shows a level 1 heading "Un título" with no "# " in it
      And the file holds "# Un título" as a new last block and every other byte as it was

    @brief:editor-blocks @id:editor-blocks-2
    Scenario: Bolding a word of a list item changes only that word
      Given part 2 holds a list whose marker is "*" and an item "dos con bandera"
      When the author bolds "bandera" and stops typing for 2 seconds
      Then the file differs from the original only by "**" around "bandera", and the list keeps its "*" markers

    @brief:editor-blocks @id:editor-blocks-3
    Scenario: A table cell is edited in place
      Given part 2 holds a table whose columns are padded and aligned
      When the author adds a letter to the cell "Iris" and stops typing for 2 seconds
      Then the file differs only inside that cell, the alignment row and the padding of the other cells as they were
      And reopening the part shows the edited cell

  @assumed
  Rule: Typing "/" at the start of a block or after a space opens a menu that filters as the author types; it takes the arrow keys, Enter, Escape and the mouse, and choosing an item removes the typed "/query". Since the design of 13 December (PropEstados «El menú «/» junto al cursor»), what it offers depends on the text: in a part, its prose's own blocks, Texto, Cita and Cambio de escena (Separador where the kit's parts hold no scenes), then Comentario and «Pedir un borrador aquí», which is off while no AI is connected and says how to connect one; in a document of the work (Semilla, Tono, Escaleta, Dónde estamos) and in notes, every block, Texto, Título 1 to 3, Lista, Lista numerada, Lista de tareas, Cita, Tabla, Bloque de código and Separador, then Imagen o archivo (round 6, media-9: it opens a file picker) and Comentario

    @brief:editor-blocks @id:editor-blocks-4
    Scenario: In a document the menu offers every block and inserts a 3×3 table with a header row
      Given the Semilla is open and the cursor is in a new empty line at its end
      When the author types "/" and sees every block, Imagen o archivo and Comentario, then types "tab" and presses Enter
      Then the menu offered only "Tabla", and the file holds a table of three columns and three rows, the first a header row, written "| --- | --- | --- |" in its alignment row

    @brief:editor-blocks @id:editor-blocks-5
    Scenario: In a part the menu offers its prose's blocks, a comment and a draft, and answers the arrow keys, Escape and a click
      Given part 2 is open, no AI is connected, and the menu is open on an empty line
      Then it offers Texto, Cita, Cambio de escena, Comentario and «Pedir un borrador aquí», the last off and saying how to connect Claude or Codex
      When the author presses the down arrow, then Escape, and opens the menu again and clicks "Cita"
      Then the first press moved the highlight to "Cita", Escape closed the menu, and the line is a quote

  @assumed
  Rule: Typing "- ", "* ", "1. ", "[ ] ", "> ", "---", three backticks, "**text**", "*text*", "~~text~~" or a backtick pair converts on the fly; the file underneath stays Markdown, and Backspace at the start of a heading or quote makes it a paragraph again

    @brief:editor-blocks @id:editor-blocks-6
    Scenario: Typing the shortcuts makes lists and quotes
      Given part 2 is open and the cursor is in a new empty line at its end
      When the author types "- uno", "1. dos", "[ ] tres" and "> cuatro", each on its own line
      Then the editor shows a list, a numbered list, a task list and a quote, and the file holds "- uno", "1. dos", "- [ ] tres" and "> cuatro"

    @brief:editor-blocks @id:editor-blocks-8
    Scenario: Backspace at the start of a heading makes it a paragraph
      Given part 2 holds the heading "# Un título"
      When the author puts the cursor at its start and presses Backspace
      Then the line is a paragraph and the file holds "Un título" with no "#"

    @brief:editor-blocks @id:editor-blocks-9
    Scenario: Strike, code and links are marks and typed marks convert
      Given part 2 holds a paragraph with strike-through, code and a link
      When the author opens it and types " **fuerte**" at its end
      Then the paragraph shows each as formatted text, "fuerte" is bold, and the file differs only by that text

  @assumed
  Rule: A document with every kind of block, opened and saved with no change, keeps every byte, and a block the editor cannot model (HTML, a footnote definition, an underlined heading) stays read-only and exact

    @brief:editor-blocks @id:editor-blocks-7
    Scenario: Nothing changes without an edit
      Given part 2 holds a heading, a paragraph, lists, a quote, a table, fenced code, a "* * *" break, an HTML block, a footnote and an underlined heading
      When the author types a letter and deletes it, and waits 4 seconds
      Then the file is byte for byte as it was

  Rule: A comment of the file (an HTML comment, from "<!--" to "-->") is edited as raw text in its block, a plain field with no formatting, and is saved byte for byte; owner decision of 2026-12-20

    @brief:editor-blocks @id:editor-blocks-10
    Scenario: The comment is edited as typed and saved as typed
      Given part 2 holds the comment "<!-- nota suelta del archivo -->" between two paragraphs
      When the author presses the comment, adds " y  más" before its closing "-->", and leaves the field with Esc
      Then the file holds "<!-- nota suelta del archivo y  más -->", every other byte is as it was, and the part still shows its blocks

    @brief:editor-blocks @id:editor-blocks-11
    Scenario: What stops being one comment is never saved
      Given the comment of part 2 is open as a field
      When the author deletes its closing "-->"
      Then the field says it is not a comment, the file is as it was, and leaving the field puts back the last comment text

    @brief:editor-blocks @id:editor-blocks-12
    Scenario: A footnote definition, an underlined heading and the marker of a scene stay read-only
      Given part 2 holds a footnote definition, an underlined heading and a scene marker
      When the author presses each of them
      Then none opens a field and the file is as it was
