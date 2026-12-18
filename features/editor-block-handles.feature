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
