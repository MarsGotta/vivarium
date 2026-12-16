Feature: The Cuaderno, the work's working memory apart from its roots

  Decisions, what each character knows and the notes on revisions are not what the text names, so they are not
  roots. They belong to a section of every work called «Cuaderno». It has «Decisiones» and «Revisiones» for every
  kit and the sections the kit adds (for narrative, «Quién sabe qué»). Each entry is plain Markdown with front
  matter under `notebook/<kind>/`, written through the store. A decision the author recorded as a root under
  `roots/decisions/` is read as a notebook decision and stays where it is.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the fixture "fixtures/notebook" added to the work "Tidewater"
    And the work holds, in its notebook, the decision «Nora ya no cuenta barcas» that retired «contaba las barcas amarradas», the revision «Parte (I) rehecha por densidad» about part 1 and the note «Iris no sabe de las cartas»
    And the work holds the decision «El faro se apaga» as a root under "roots/decisions/" and the secret «Las cartas», known by Nora since part 1

  @assumed
  Rule: «Cuaderno» is the last of the work's fixed documents, after Semilla, Tono, Escaleta and Dónde estamos, and opens in place of the editor with one section for each kind, each a list with the newest first (owner decision of 2026-12-12)

    @id:notebook-1
    Scenario: The Cuaderno shows decisions, revisions and who knows what
      When the author chooses «Cuaderno» in the navigator
      Then the sections «Decisiones», «Revisiones» and «Quién sabe qué» are shown
      And «Decisiones» lists «Nora ya no cuenta barcas» and «El faro se apaga», «Revisiones» lists «Parte (I) rehecha por densidad», and «Quién sabe qué» lists «Iris no sabe de las cartas» and, from the root that declares it, «Las cartas» with «Lo saben: Nora»
      And a decision, once opened, shows what holds now, what it replaced, its retired phrases as chips, its day, its state and the places that still tell the replaced version
      And the author's files are byte-identical after browsing

  @assumed
  Rule: «Nueva entrada» in a section writes a Markdown file under `notebook/<kind>/` through the store, dated today; a revision may be linked to a part, which it opens

    @id:notebook-2
    Scenario: A new revision linked to a part
      When the author starts a new entry in «Revisiones» called "7 (II) rehecha por densidad" about part 2 and creates it
      Then "notebook/revisions/7-ii-rehecha-por-densidad.md" holds the type "Revision", today's day and the part it is about
      And the entry offers «Abrir la parte», which opens part 2

  @assumed
  Rule: Decisions, and the entries of any other kind, are not roots: the list of «Raíces» and its counts, the table of metrics, the relation pickers and the root search leave them out, and the map keeps them out by default; a secret that declares who knows what stays a root

    @id:notebook-3
    Scenario: Decisions leave the roots and the metrics
      When the author opens «Raíces» and then «Métricas»
      Then neither shows «Nora ya no cuenta barcas», «El faro se apaga» or the type «Decisión»
      And «Las cartas» is still among the roots

  @assumed
  Rule: Every retired phrase of every entry, in both places and whatever its kind, is watched by Comprobar, which only warns, and «Ver la decisión» opens the entry in the Cuaderno

    @id:notebook-4
    Scenario: Comprobar warns about a phrase of a notebook decision
      Given part 2 is open and says «Nora contaba las barcas amarradas»
      When the author presses «Comprobar»
      Then a card names «Nora ya no cuenta barcas» with «Ahora: Nora mira el mar.»
      And the author's files are byte-identical after the check
      And «Ver la decisión» opens that entry in the Cuaderno

  @assumed
  Rule: An entry is edited where it is: its fields, its phrases and its text are saved to its own file, and what the author did not touch keeps its bytes

    @id:notebook-5
    Scenario: Editing a decision
      When the author opens «Nora ya no cuenta barcas», adds the phrase «cuenta las barcas» and saves
      Then the file keeps its other lines and holds both phrases

  @assumed
  Rule: The date of an entry is edited as a date in a Kimen date field that says the day in short Spanish, and the file keeps the day as «2026-12-13» (the backlog row docs-date-fields-iso)

    @id:notebook-date-1
    Scenario: Choosing another day
      When the author opens «Nora ya no cuenta barcas», sees its date as «vie 11 dic», chooses the 13th of December 2026 in the date field and saves
      Then the field says «dom 13 dic» and the file holds «x-vivarium-decided-on: "2026-12-13"» with its other lines as they were

  @assumed
  Rule: Bringing in a list of retired phrases makes one entry for each reason: the kind the list says («tipo: decisión», «saber» or «revisión», also in English) wins; otherwise the words of the reason tell a revision («rehecha», «retocad…», «se publicó», «densidad», «al rehacer») or what someone knows («no sabe», «sabe que», «no ve», «se entera», «hasta que»), and everything else is a decision; the phrases stay with their entry, and the entries go to `notebook/<kind>/`

    @id:notebook-6
    Scenario: A list is brought in by kind
      Given a list with entries that say their kind, entries whose reason tells it and entries that tell nothing
      When the author brings the folder in
      Then each entry is a file of the notebook of the kind it says or its reason tells, with its phrases and the day its reason says
      And every phrase is still watched by Comprobar

  @assumed
  Rule: «read_notebook» is a read-only tool of the chat, the review and the close that answers by kind; «read_decisions» and «propose_decision» go on working, and a proposed decision is made as a notebook entry only when the author accepts it

    @id:notebook-7
    Scenario: The agents read the notebook
      When an agent calls "read_notebook" with no kind, with "revision" and with a kind the work does not have
      Then it gets every kind, only revisions, and a refusal that names the kinds
