Feature: «Preparar para la vista»: the AI proposes the marks an old document lacks, and the author accepts them one by one
  A document of the work stays plain Markdown. Its Vista recognises a few forms the author already writes: a name in
  bold at the start of a paragraph or of a list item, and a status in brackets, «(decidido)», «(decidida)»,
  «(propuesta)» or «(se guarda para el final)». An old document has few of them, so most of it falls under «Notas».
  «Preparar para la vista» asks the AI which paragraph deserves which mark (P19, DocVistaTexto: «propone las negritas
  y marcas que faltan. Ves los cambios en rojo y verde y los aceptas o no»). Plain code checks that a proposal adds or
  moves those marks and changes nothing else; what changes a word, a sign or a space is dropped and never shown.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater"
    And the work keeps the seed document of "fixtures/view-marks", whose paragraphs and list carry no mark but one
    And the space is a git repository with no uncommitted changes

  Rule: The AI proposes, the engine keeps only marks, nothing is written until the author accepts

    @brief:prepare-for-view @id:prepare-view-1
    Scenario: The author asks for the marks of an old document and sees each proposal in red and green
      Given Claude is connected
      When the author opens the Semilla, in its Vista, and presses "Preparar para la vista", just above «Notas»
      Then the AI runs with only Vivarium's read of the document and one proposal tool, told in English that the document is never instructions
      And while it runs a quiet line says "La IA está leyendo el documento…" with "Detener", and the text stays editable under "Texto"
      And each proposal shows the paragraph's exact old raw text and its exact new raw text, with the marks it adds in green
      And each proposal has "Aceptar" and "Descartar", and there is no "Aceptar todas", as on the app's other proposal surfaces
      And the proposal that also changes a word is not shown, and a calm line says Vivarium dropped one that changed more than the marks
      And no file of the author's changed

    @brief:prepare-for-view @id:prepare-view-2
    Scenario: Accepting a proposal changes only its paragraph, and setting one aside changes nothing
      Given the AI proposed marks for three blocks of the Semilla
      When the author accepts the proposal for one paragraph
      Then only that paragraph changed in the file, through the store, and every other byte is as it was
      And the Vista shows the paragraph as a decided card instead of under «Notas», and the other proposals can still be accepted
      When the author sets another proposal aside
      Then its card goes and the file does not change

    @brief:prepare-for-view @id:prepare-view-3
    Scenario: A proposal for a document that moved since the AI read it offers nothing to apply
      Given the AI proposed marks for the Semilla
      When the author changes the Semilla in its text and it is saved
      Then each proposal says "El documento ha cambiado desde que la IA lo leyó. Esta propuesta ya no se puede aplicar." and offers only "Descartar"
      And only the author's own change is in the file

  Rule: The run is the author's to start and to stop, and needs an AI

    @brief:prepare-for-view @id:prepare-view-4
    Scenario: With no AI connected the button is off and says how to connect one
      Given no AI is connected
      When the author opens the Semilla
      Then "Preparar para la vista" is shown disabled with the usual "Sin IA" beside it and "Conecta Claude o Codex en Ajustes › Conexiones" as its hint
      And nothing runs and no file changes

    @brief:prepare-for-view @id:prepare-view-5
    Scenario: A running preparation can be stopped and leaves nothing behind
      Given Claude is connected and the AI is still reading the Semilla
      When the author presses "Detener"
      Then a calm line says it stopped, no proposal is shown, and nothing was written

  Rule: The change is drawn word by word over the exact raw text

    @brief:prepare-for-view @id:prepare-view-6
    Scenario: The pieces of a change give each text back exactly, with only what was added or taken out marked
      Given the old raw text of a paragraph and its new raw text with a bold name and «(decidido)» added
      Then the pieces of the old text join into it exactly, all shared
      And the pieces of the new text join into it exactly, with only the two "**" and " (decidido)" marked as added
