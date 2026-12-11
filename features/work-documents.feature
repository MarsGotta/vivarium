Feature: The work's documents in the navigator

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository whose author identity is set

  @assumed
  Rule: At the top of the navigator, above "Ramas" and "Raíces", a section headed "Árbol" lists the work's documents that exist at its root, in this order: "Semilla" ("zeed.md"), "Tono" ("tone.md"), "Escaleta" ("outline.md") and "Dónde estamos" ("where-we-are.md"), as design/canvas/Navegador.dc.html draws them; when the work has none of them the section is not shown and takes no space

    @brief:work-documents @id:docs-1
    Scenario: The documents that exist are listed, and only those
      Given the work holds "zeed.md" of type "Zeed", "tone.md" of type "Tone" and "where-we-are.md" of type "State", and no "outline.md"
      When the author opens the work "Tidewater"
      Then the navigator shows, above its tabs "Ramas" and "Raíces", the heading "Árbol" and the rows "Semilla", "Tono" and "Dónde estamos", in that order, and no row "Escaleta"
      And the navigator marks no row of the section, because the document open in the editor is part 2
      And the tab "Ramas" starts right below the last row of the section, as in the drawing

    @brief:work-documents @id:docs-2
    Scenario: A work without any of the documents shows no section and the tabs take its place
      Given the work holds none of "zeed.md", "tone.md", "outline.md" and "where-we-are.md"
      When the author opens the work "Tidewater"
      Then the navigator shows no heading "Árbol" and no row "Semilla", "Tono", "Escaleta" or "Dónde estamos"
      And the tabs "Ramas" and "Raíces" start at the top of the navigator, 12 points below its top edge, with no empty space above them

  @assumed
  Rule: Choosing a document opens it in the editor as a branch is opened, under its name, with its prose and never its front matter, editable, and what the author types is saved through the store like a branch's text, with the front matter unchanged; the navigator marks the document, the resume offer ends, and "where-we-are.md" keeps the resume's rules

    @brief:work-documents @id:docs-3
    Scenario: A document opens, is edited and is saved like a branch
      Given the work holds "tone.md" of type "Tone" with the text "Frases cortas. Nada de adverbios en -mente."
      When the author chooses "Tono" in the navigator
      Then the editor shows the title "Tono" and the paragraph "Frases cortas. Nada de adverbios en -mente.", and none of its front matter
      And the navigator marks "Tono" and no branch, and the screen no longer shows an offer "Seguir en…"
      And when the author types " Voz de Nora." at the end of that paragraph and stops for 2 seconds, "tone.md" holds the front matter as it was and the text "Frases cortas. Nada de adverbios en -mente. Voz de Nora.", and no other file of the work changed
      And choosing "Dónde estamos" with the text "Nora no suelta las cartas." and editing it the same way makes the next opening of the work show "Dónde estamos" with the edited text and "editado hoy"

  @assumed
  Rule: At the foot of the navigator, under a line, the author space's name heads the rows "Tu voz" and "Ajustes", as design/canvas/Navegador.dc.html draws them (it draws "Guía de práctica" too, which stays out until a screen of it exists); "Tu voz" opens the author's voice, and going back returns to the same work, branch and text, and "Ajustes" opens the settings

    @brief:work-documents @id:docs-5
    Scenario: The foot of the navigator opens the voice and the settings
      Given the work "Tidewater" is open on part 2, and the author typed " Ya." at its end less than 2 seconds ago
      Then the foot of the navigator shows the name of the author space, then the rows "Tu voz" and "Ajustes", and no row "Guía de práctica"
      When the author chooses "Tu voz"
      Then the voice screen is shown, and "part-2.md" holds " Ya." at the end of its last paragraph
      And going back from it shows the work "Tidewater" with part 2 open and its text as it was

  @assumed
  Rule: The title bar has, as design/canvas/BarraTitulo.dc.html draws them, a button "Mostrar u ocultar el navegador" after the window controls and a button "Mostrar u ocultar el panel" at its right end; each hides or shows its region, the editor takes the room, and the choice is kept for as long as the work is open

    @brief:work-documents @id:docs-6
    Scenario: The navigator and the panel hide and show from the title bar
      Given the work "Tidewater" is open on part 2
      When the author presses "Mostrar u ocultar el navegador"
      Then the navigator is not shown and the editor is wider
      When the author presses "Mostrar u ocultar el panel"
      Then the panel is not shown either, and the editor takes the whole width
      When the author presses "Mostrar u ocultar el navegador" again and chooses part 1
      Then part 1 is open, the panel is still not shown, and the navigator is shown again
      When the author presses "Mostrar u ocultar el panel" again
      Then the navigator and the panel are shown as before

  @assumed
  Rule: The documents section matches the design canvas, in light and dark

    @brief:work-documents @id:docs-4
    Scenario Outline: The section looks as drawn, in <appearance>
      Given the appearance is <appearance>, the window is 1440 by 900 points, and the work holds "zeed.md", "tone.md", "outline.md" and "where-we-are.md"
      When the author opens the work "Tidewater" and chooses part 2 in the navigator
      Then the heading "Árbol" with its "?", the four rows with their icons and names, the tabs below them, the foot of the navigator (docs-5) and the two buttons of the title bar (docs-6) match their drawing in "<drawing>" in place, sizes, type, colors, icons and copy

      Examples:
        | appearance | drawing                          |
        | light      | design/canvas/Main.dc.html       |
        | dark       | design/canvas/OscuroMain.dc.html |
