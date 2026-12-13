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

  @assumed
  Rule: Choosing «Escaleta» opens the outline's own text, formatted and editable as now, and below it, under «La obra, rama a rama», the work's real structure in reading order; the section is read from the tree and its types, never from fixed levels, and reading it writes nothing (owner request, 2026-12-12: the Escaleta "is impossible to read": make it "more intuitive and connected to the corresponding branches")

    Background:
      Given the fixture "fixtures/outline" is added to the work "Tidewater": its "outline.md", a published episode «Primera marea» with its eve «Marta» and a chapter told by Nora with two published parts, and the roots "nora.md"
      And the work also holds episode 3 with chapter 5, whose part 1 is published and whose part 2 is a draft and the one the author wrote last

    @brief:escaleta-view @id:docs-7
    Scenario: The outline's text stays on top, formatted, and the work is shown below it section by section
      When the author chooses «Escaleta» in the navigator
      Then the editor shows the title «Escaleta» and, formatted and editable, the headings, the list and the table of "outline.md"
      And below that text, after a heading «La obra, rama a rama», one section is shown for each branch whose type holds a plan, in reading order: «1 · Primera marea» and «Episodio 3»
      And each section shows its title and its number as the navigator shows them, a quiet label with its type, its status, and, for a type that holds a plan, the first lines of the text the branch itself holds
      And "outline.md" and every other file of the work are byte-identical after browsing

    @brief:escaleta-view @id:docs-8
    Scenario: A row says the title, the type, the status with its day, who tells it, the words, and where the author resumes
      Given «Episodio 3» is open in the view
      Then it lists, in reading order and indented by what each sits inside, «Capítulo 5», «Parte (I)» and «Parte (II)», each with its type as a quiet label, its status («publicada», «borrador») and its words
      And a row that has a point of view of its own shows who tells it, and a row that has none shows nothing in that place
      And a published row shows its day beside its status, and a scheduled one the day planned for it
      And «Parte (II)», where the author resumes, carries «Sigues en», and no other row does

    @brief:escaleta-view @id:docs-9
    Scenario: A row opens its branch and a section's title opens the branch's own document
      When the author chooses the row «Parte (II)» in the view
      Then the editor shows part 2 under its title, with its text, and the navigator marks it
      When the author goes back to «Escaleta» and chooses the title «Episodio 3»
      Then the editor shows episode 3's own document

    @brief:escaleta-view @id:docs-10
    Scenario: A published section starts folded, the one that holds «Sigues en» starts open, and each can be folded or unfolded
      When the author chooses «Escaleta» in the navigator
      Then «1 · Primera marea», whose units are all published, is folded: its title and its status are shown and its rows are not, and «Episodio 3» is open
      When the author unfolds «1 · Primera marea»
      Then its rows are shown: the eve, the chapter and its two parts
      When the author folds «Episodio 3»
      Then «Sigues en» is still shown beside its title

    @brief:escaleta-view @id:docs-11
    Scenario: The words of the outline that name a branch are links to it, drawn over the text and never written into it
      Given the outline says «capítulo 5», «Primera marea» between quotes, «parte (II) del capítulo 5», «Episodio 3» and «capítulo 9», and the work has no chapter 9
      Then «capítulo 5», «Primera marea», «parte (II) del capítulo 5» and «Episodio 3» are shown as links, and «capítulo 9» is plain text
      When the author ⌘-clicks the link «parte (II) del capítulo 5»
      Then the editor shows part 2
      And "outline.md" is byte-identical to what it was

    @brief:escaleta-view @id:docs-12
    Scenario: A work with no branch yet says what will appear and how to add branches
      Given the work holds "outline.md" and no branch
      When the author chooses «Escaleta» in the navigator
      Then, under «La obra, rama a rama», the view says that the branches will appear there in reading order, with their status and point of view, and that they are added with «+» beside «Ramas» in the navigator
      And it shows no section and no row

    @brief:escaleta-view @id:docs-13
    Scenario: A work of texts with no plan, no type and no point of view shows only rows
      Given the work holds only two texts at its top, «Marea» and «Faro»
      When the author chooses «Escaleta» in the navigator
      Then the view shows one section with no title and the rows «Marea» and «Faro», each with its status and its words
      And no row shows a type, a point of view or a plan, and no column is left empty for them

  @assumed
  Rule: A link of the outline's text is a link only with ⌘: a plain click places the caret for editing, ⌘-click opens the branch, the pointer over it shows a Kimen tooltip «⌘ clic para abrir {branch}», and a caret inside it shows a quiet «Abrir» button (and ⌘↵) that follows it (coordinator, 2026-12-12)

    @brief:escaleta-view @id:docs-15
    Scenario: A plain click keeps editing in place
      Given the Escaleta is open with its links
      When the author moves the pointer over «capítulo 5»
      Then a tooltip says «⌘ clic para abrir Capítulo 5»
      When the author clicks it, without ⌘
      Then the Escaleta is still open, the caret is in the link, and a button «Abrir Capítulo 5» is shown beside it
      And what the author types goes where the caret was, and the file changes by nothing else

    @brief:escaleta-view @id:docs-16
    Scenario: ⌘-click and the «Abrir» button open the branch
      When the author ⌘-clicks «Episodio 3»
      Then the editor shows episode 3
      When the author goes back to «Escaleta», clicks «capítulo 5» and presses «Abrir Capítulo 5»
      Then the editor shows chapter 5

  @assumed
  Rule: The view of the Escaleta matches the design canvas, in light and dark: no artboard drew it, so "design/canvas/Escaleta.dc.html" and "design/canvas/OscuroEscaleta.dc.html" draw it with the canvas's own paper, cards, rows, type and moss

    @brief:escaleta-view @id:docs-14
    Scenario Outline: The view looks as drawn, in <appearance>
      Given the appearance is <appearance>, the window is 1440 by 900 points, and the work holds the fixture of docs-7
      When the author opens the work "Tidewater" and chooses «Escaleta» in the navigator
      Then the section's heading, a section's head, its plan and its rows, and the links of the text match their drawing in "<drawing>" in place, sizes, type, colors and copy

      Examples:
        | appearance | drawing                            |
        | light      | design/canvas/Escaleta.dc.html     |
        | dark       | design/canvas/OscuroEscaleta.dc.html |
