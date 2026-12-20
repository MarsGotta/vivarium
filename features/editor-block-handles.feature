Feature: Every block of the editor has a handle, as in Notion: drag it, open its menu, move it with the keys

  Background:
    Given a prepared author space at "fixtures/tidewater-space" that holds "vivarium.yml" at its root
    And the work "tidewater" has the part "part-2.md" of level part, which holds seven blocks: three paragraphs, a scene break, a paragraph, a comment of the file the editor cannot model, and a last paragraph

  @assumed
  Rule: A handle («⋮⋮») and a «+» appear at the left of the block under the pointer, in a part, in a document of the work and in the text of a root; they never show while the author types and come back when the pointer moves; they are as quiet as the rows' other actions (the third ink, moss on hover); owner request of 17 December

    @brief:block-handles @id:block-handles-1
    Scenario: The handle shows on hover and goes while typing
      Given part 2 is open and the pointer is on its third block
      Then «Insertar un bloque debajo» and «Arrastra para mover el bloque. Púlsalo para ver sus acciones.» show at the left of that block, level with its first line
      When the author types a letter
      Then the handle is gone
      When the pointer moves over another block
      Then the handle shows at that block

  @assumed
  Rule: Dragging a block by its grip moves it to where the moss drop line says; the dragged block is dimmed while it moves, and the block, once dropped, stays selected; a block the editor shows as it is and a scene break move too; the file holds every block byte for byte in the new order, and Cmd+Z undoes the move; owner request of 17 December

    @brief:block-handles @id:block-handles-2
    Scenario: A paragraph is dragged to the top
      Given the pointer is on the third block of part 2
      When the author drags its grip above the first block and drops it
      Then the paragraph is the first block and the file holds the same seven blocks, the dragged one first, each with its own bytes and one blank line between blocks
      And Cmd+Z puts the paragraph back and the file is as it was

    @brief:block-handles @id:block-handles-3
    Scenario: A block the editor cannot model and a scene break move too
      Given part 2 is open
      When the author drags the comment of the file above the paragraph before it, and then the scene break above the second block
      Then the file holds the comment and the scene break in their new places, spelled as they were
      And dropping a block on the place it already is writes nothing

  @assumed
  Rule: The grip's menu (a Kimen menu) offers «Mover arriba», «Mover abajo», «Duplicar» and «Eliminar», each with its shortcut; in a document it also offers «Convertir en» with «Párrafo», «Título», «Lista» and «Cita»; a block the editor cannot model can be moved but not copied or taken away; every action is one step of the undo history; owner request of 17 December

    @brief:block-handles @id:block-handles-4
    Scenario: The menu moves, copies and removes a block, and Cmd+Z undoes each
      Given the pointer is on the first block of part 2
      When the author presses the grip, which offers «Mover arriba» off, «Mover abajo», «Duplicar» and «Eliminar», and chooses «Mover abajo», then «Duplicar» on the block now second, then «Eliminar» on the first
      Then each change shows at once and the file follows
      And three Cmd+Z give back the part as it was

    @brief:block-handles @id:block-handles-8
    Scenario: In a document the menu turns a block into a title
      Given the Tono holds three paragraphs
      When the author presses the grip of the second one and chooses «Título»
      Then the block is a title and the file holds it as "# Nada de adverbios." with every other byte as it was

  @assumed
  Rule: Cmd+Shift+Up and Cmd+Shift+Down move the block with the caret, or the blocks selected whole; Esc selects the block with the caret (a quiet moss outline) and Esc again lets go; Shift with the arrows extends the selection; Backspace or Delete takes the selected blocks away; Cmd+D copies the block or the selection; each is one step Cmd+Z undoes; the marker of the first scene stays first; owner request of 17 December

    @brief:block-handles @id:block-handles-5
    Scenario: The keys move, select, extend, remove and copy
      Given the caret is in the second block of part 2
      When the author presses Cmd+Shift+Down and Cmd+Shift+Up twice, Esc, Shift+Down, Cmd+Shift+Down, Backspace, Esc and Cmd+D
      Then each key does what it says, the first block does not go higher, and the file holds the blocks in the order they were left
      And six Cmd+Z give back the part as it was

  @assumed
  Rule: «+» opens the «/» menu in a new line under the block; the menu is the one of the text it is in; a line the author leaves empty writes nothing

    @brief:block-handles @id:block-handles-6
    Scenario: «+» opens the menu of a part's prose
      Given the pointer is on the second block of part 2
      When the author presses «+»
      Then a new line holding «/» sits under the block and the menu offers Texto, Cita, Cambio de escena, Comentario and «Pedir un borrador aquí»
      And when the author closes the menu and leaves the line empty the file is as it was

  @assumed
  Rule: In an approved, scheduled or published part, which is protected, there is no handle and no «+»: a lock stands where the handle would be and says «El texto está protegido: desbloquéalo para mover o cambiar bloques.»; no key moves a block

    @brief:block-handles @id:block-handles-7
    Scenario: A protected part cannot be moved
      Given part 2 is approved and open
      When the pointer is on a block, and the author presses Cmd+Shift+Down and Esc
      Then only the lock shows, no block moves or is selected, and the file is as it was

  @assumed
  Rule: «Duplicar» and «Eliminar» in the grip's menu also work on a block the editor cannot model (an HTML comment, a footnote definition, a scene break), because the author chose them explicitly; the engine writes the copy or leaves the block out only when the save says so, and still refuses a save that merely loses such a block; every other block keeps its bytes and Cmd+Z undoes each; a scene break is taken away by joining its scenes and a copy of it is the break alone; owner request of 18 December

    @brief:block-handles @id:block-handles-9
    Scenario: A comment of the file and a footnote definition are copied and taken away from the menu
      Given part 2 holds a paragraph, a title, a list, a comment of the file, a paragraph, a scene break, a paragraph with a footnote mark, the footnote definition and a table
      When the author chooses «Duplicar» on the comment, undoes it, chooses «Eliminar» on it, undoes it, and does the same with the footnote definition
      Then each choice shows at once, the file holds the copy or lacks the block, no other byte changes, and each Cmd+Z gives back the file as it was
      And «Duplicar» on the scene break adds a second break and «Eliminar» on it joins its scenes

  @assumed
  Rule: A list item and a table row (not its header row) have a handle of their own, level with the item; dragging it, or «Mover arriba», «Mover abajo», «Duplicar» and «Eliminar» in its menu, change the order of the items inside their list or table and nothing else, the other items keep their bytes, and the last item of a list stays; Cmd+Shift+Up and Down with the caret in an item move the item; the blocks of a list or table are moved whole with the margin selection or with Esc; owner request of 18 December

    @brief:block-handles @id:block-handles-10
    Scenario: Items and rows move inside their list and table
      Given part 2 holds a list of three items spelled with a wide marker and a table of three body rows
      When the author drags the last item above the first, uses «Mover abajo» on the second, drags the last row to the top and duplicates and removes an item from its menu
      Then the list and the table hold the items in the new order, every untouched item and row keeps its own bytes, the menu of an item has no «Convertir en», and each Cmd+Z undoes one change

  @assumed
  Rule: Pressing in the left margin of the text and dragging selects every block the pointer goes over, in a quiet moss wash; the handle shows for the selection, which works with the grip's menu, Backspace or Delete, Cmd+D and dragging the grip; a selection that holds a scene break is not taken away with Backspace; a protected part cannot be selected from the margin; owner request of 18 December

    @brief:block-handles @id:block-handles-11
    Scenario: Blocks selected from the margin are copied, moved and taken away
      Given part 2 is open
      When the author presses in the margin beside the first block and drags to the third, presses Cmd+D, then Backspace, selects two blocks again and drags their grip below the comment of the file
      Then the three blocks are selected, a copy of them follows, Backspace takes the copy away, and the two selected blocks move together with the file following

    @brief:block-handles @id:block-handles-12
    Scenario: A selection that holds a scene break stays when Backspace is pressed
      Given the author selected from the margin the paragraph, the scene break and the paragraph after it
      When the author presses Backspace
      Then no block is taken away and the file is as it was

  @assumed
  Rule: The grip's menu opens once on a click and stays open, and acts on the block whose grip opened it, whether it was opened with the pointer or with Enter on the focused grip; it is shut, and forgets its blocks, when another part or document opens; bug review of 18 December

    @brief:block-handles @id:block-handles-13
    Scenario: A click opens the menu once
      Given the pointer is on a block of part 2
      When the author presses and releases the grip
      Then the menu is open

    @brief:block-handles @id:block-handles-14
    Scenario: The keyboard's menu acts on its own block
      Given the author opened the menu of one block and closed it with Esc
      When the author puts the pointer on another block, focuses its grip, presses Enter and chooses «Eliminar»
      Then the second block is gone and the first is still there

    @brief:block-handles @id:block-handles-19
    Scenario: The open menu does not outlive the part
      Given the menu of a block of part 2 is open
      When the author opens another part
      Then the menu is shut and nothing in the new part changes

  @assumed
  Rule: Esc selects the block with the caret only when nothing else uses that Esc (focus mode, a menu, a popover, a dialog); only Cmd+D copies a block, Ctrl+D stays the Mac's delete of the next character, and the marker of the first scene is never copied; «Convertir en» on a block selected whole turns every item of a list; bug review of 18 December

    @brief:block-handles @id:block-handles-15
    Scenario: Esc that leaves focus mode selects nothing
      Given part 2 is open in focus mode with the caret in a paragraph
      When the author presses Esc and then Backspace
      Then focus mode is left, no block is selected or taken away, and the file is as it was

    @brief:block-handles @id:block-handles-16
    Scenario: Select all and Cmd+D do not copy the first scene's marker
      Given a part whose first block is the marker of its first scene
      When the author selects all and presses Cmd+D
      Then the file holds the marker once

    @brief:block-handles @id:block-handles-17
    Scenario: Ctrl+D does not copy the block
      Given the caret is inside a paragraph
      When the author presses Ctrl+D, and then Cmd+D
      Then Ctrl+D copied nothing and Cmd+D copied the block

    @brief:block-handles @id:block-handles-18
    Scenario: A whole list is turned into text
      Given a list of three items is selected whole
      When the author chooses «Texto» in the grip's menu
      Then each item is a paragraph

  Rule: A block dragged from the editor onto another part or document of the navigator goes to the end of that file in one step: both files change or neither does, each over the bytes it was read with, and the move can be undone; round 11

    @brief:block-handles @id:block-handles-20
    Scenario: A block goes to another part and comes back
      Given part 2 is open with its handle showing on its second block
      When the author drags the grip onto the row of the chapter in the navigator, drops it, and presses «Deshacer»
      Then the row wore its mark while the pointer was over it, no drop line was drawn in the text, the block reached the end of the chapter's file with its bytes and left part 2, and «Deshacer» left both files as they were

    @brief:block-handles @id:block-handles-21
    Scenario: A part with protected text takes no block
      Given part 2 is open with its handle showing on its second block
      When the author drops the block on the row of the published part
      Then the author is told the text is protected and neither file changes
