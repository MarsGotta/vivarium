Feature: What the author decided about the plot, and where the replaced version is still told

  A decision removed from the plot used to leave ten documents telling the old version, because the only check
  looked at links. A decision is now the author's own data: a root of the kit's decision type (Markdown with front
  matter) that says when it was decided and by whom, what holds now, what it replaced, how the replaced version was
  told and whether the decision is in force. A scanner without a model finds the retired phrases wherever the work
  still tells them, Comprobar and the decision's own page show them with their quote and place, Claude proposes
  the change for each place as its own proposal and the author accepts them one by one.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the fixture "fixtures/plot-decisions" added to the work "Tidewater"
    And the work holds the decision "Nora espera sola", decided on 2026-12-10 by «La autora», that replaced «Iris esperaba con Nora» and retired the phrases «Iris esperaba con Nora» and «esperaban juntas»
    And part 1 is published and says «Las dos esperaban juntas en la verja.», part 2 is a draft and says «Iris esperaba con Nora, sin decir nada.», the outline says «Las dos esperaban juntas.» and the root «Iris» says «En el muelle, Iris esperaba con Nora hasta que salía el ferry.»

  @assumed
  Rule: A decision is a root of the kit's type «Decisión», created like any root from the navigator, with the fields «Cuándo», «Quién lo decidió», «Qué se decidió», «Qué sustituye», «Frases retiradas» and «Estado» («decidida» or «retirada»); its type, folder and field keys are the kit's data, and the code names none of them (owner decision of 2026-12-12: plot decisions are author data in the log)

    @brief:m-decisions @id:decisions-1
    Scenario: The author creates a decision from the navigator
      When the author adds a root of the type «Decisión» called "La barca se hunde" in «Raíces»
      Then "roots/decisions/la-barca-se-hunde.md" holds the type "Decision" and a front matter line for each of those six fields, and the page of the root shows those labels
      And no other file of the work changed

  @assumed
  Rule: Comprobar tells, without a model, every sentence of the checked part that tells a retired phrase of a decision in force, with its quote, its paragraph, the decision, its day and what holds now; it only warns, and it never changes a word or blocks

    @brief:m-decisions @id:decisions-2
    Scenario: A part that still tells the old version gets a card
      Given part 2 is open
      When the author presses «Comprobar»
      Then the first phase shows a card with «Iris esperaba con Nora, sin decir nada.», its paragraph, «Nora espera sola» with the day «2026-12-10» and «Ahora: Nora espera sola en el muelle.»
      And the card offers «Ver la decisión», which opens the decision's page
      And the author's files are byte-identical after the check

    @brief:m-decisions @id:decisions-3
    Scenario: A retired decision, or a part that does not tell the old version, gets no card
      Given the decision's «Estado» says «retirada» and part 2 is open
      When the author presses «Comprobar»
      Then no card about a decision is shown

  @assumed
  Rule: The decision's own page lists every branch, root and document of the work (the Semilla, the tone, the outline, where we are, the episode plans) that still tells the old version, with the sentence, its paragraph and whether it is published text, and browsing it writes nothing

    @brief:m-decisions @id:decisions-4
    Scenario: The page says where the old version is still told
      When the author opens the decision «Nora espera sola»
      Then its page says «Hay 4 lugares que siguen contando lo anterior.»
      And it lists «Parte (II)» with its sentence, «Parte (I)» marked «Publicado», «Escaleta» and «Iris», each with its sentence and paragraph
      And the decision itself is not listed, and the author's files are byte-identical

  @assumed
  Rule: «Proponer los cambios» asks Claude for a change for each sentence; each change is kept apart, shown as the sentence and its replacement, and nothing is written until the author accepts it one by one, rejects it or edits it first; a change whose replacement still tells a retired phrase, whose quote does not tell one or that points outside the places the decision names is refused, and what the author decides is logged like any proposal

    @brief:m-decisions @id:decisions-5
    Scenario: The changes are proposed apart and decided one by one
      Given Claude Code is connected
      When the author presses «Proponer los cambios»
      Then the page shows 4 changes, one for each place, «0 aceptados de 4», and no file of the work changed
      And the changes the engine must refuse (a quote that does not tell the old version, a replacement that still does, a path outside the work and an absolute path) were refused
      When the author accepts the change of part 2
      Then part 2 holds «Nora esperaba sola, sin decir nada.» and the other three files are as they were
      When the author rejects the change of the outline with a reason and accepts the change of «Iris»
      Then the outline is as it was, «Iris» holds its change confirmed that day, and the page says «2 aceptados de 4»
      And the decision log holds two acceptances and one rejection with its reason

    @brief:m-decisions @id:decisions-6
    Scenario: What no longer tells the old version leaves the list
      Given the author accepted the change of part 2
      Then the page says «Hay 3 lugares que siguen contando lo anterior.» and Comprobar of part 2 shows no card

  @assumed
  Rule: Every editorial run (review, consistency, chat, draft, close and the propagation itself) reads the plot decisions with "read_decisions": each with who and when, what holds now, what it replaced, its retired phrases, whether it is in force and the places that still tell it, plus the list of phrases in force that no run may write or keep; "read_story_state" counts the decisions not yet propagated; reading writes no file

    @brief:m-decisions @id:decisions-7
    Scenario: A run reads the decisions and the phrases to avoid
      When Claude proposes the changes of the decision
      Then its "read_decisions" answer lists «Nora espera sola» with its two retired phrases, «decidida», and 4 places that still tell it
      And the answer's list of phrases to avoid holds both phrases, and a retired decision adds none

  @assumed
  Rule: The cycle close may propose to record a decision the part settles, as a new root the author accepts or rejects; accepting creates the file with the day and the retired phrases, marked as confirmed, and never replaces a root; a proposal without phrases, or that repeats a decision the work has, is refused

    @brief:m-decisions @id:decisions-8
    Scenario: The close proposes a decision and the author accepts it
      Given Claude proposes during the close of part 2 the decision «La barca se hunde» with the phrase «la barca a flote»
      Then the close lists it as a new decision and no file was made
      When the author accepts it
      Then "roots/decisions/la-barca-se-hunde.md" exists with that phrase and the day, and the decision is watched from then on

  @assumed
  Rule: Bringing in a folder reads the author's list of retired phrases, when the folder or the space has one (such as ".continuidad/retirado.yml": plain phrases, entries with phrase, reason, day and what holds now, or a mapping of phrase to reason), offers it in the group «Documentos» as «Decisiones de la trama» and, when accepted, makes one decision root for each reason, with its phrases, day and what holds now; the list itself stays where it was

    @brief:m-decisions @id:decisions-9
    Scenario: The list of retired phrases becomes decisions of the log
      Given the folder "faro/" holds ".continuidad/retirado.yml" with three phrases, two of them with the same reason
      When the author goes through the proposal and applies the migration
      Then the plan has a row «Decisiones de la trama» for the list
      And "faro/roots/decisions/" holds two decisions, one with the two phrases that share a reason, and the list is byte-identical

  @assumed
  Rule: Nothing about a decision is read or written through an id that is not the work's own: an id with «../», an absolute path or a path of another kind of file is refused by every command and tool, and nothing is read or written outside the work

    @brief:m-decisions @id:decisions-10
    Scenario: Made-up ids are refused
      When a command or a tool is given «../fuera.md», «/etc/passwd» or the id of a root that is not a decision
      Then it is refused and no file changed

  @assumed
  Rule: The cards of Comprobar and the page of a decision use the system the canvas draws, in light and dark

    @brief:m-decisions @id:decisions-11
    Scenario Outline: The card and the page look as the system draws them, in <appearance>
      Given the appearance is <appearance>
      Then the card of Comprobar has the surface, radius, padding, gap, type and button of the «Ris» card of "<drawing>"
      And the page's list uses the raised surface, line and radius of that card, and every text keeps 4.5:1 contrast

      Examples:
        | appearance | drawing                              |
        | light      | design/canvas/Comprobar.dc.html      |
        | dark       | design/canvas/OscuroComprobar.dc.html |
