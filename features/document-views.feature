Feature: The work's documents as views (P19)

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater", its roots from "fixtures/roots", Iris telling chapter 5 and Nora its second part
    And the work holds "zeed.md", "tone.md" and "outline.md", the Semilla written in the shapes the Vista recognises, in invented text
    And the space is a git repository whose author identity is set, and today is 19 December 2026

  @assumed
  Rule: The Semilla, the Tono, the Escaleta, Dónde estamos and the Guía de práctica open in their Vista, drawn from what is already written; «Vista · Texto» at the top right of the document switches to the editor, and the choice is kept for that document while the app runs. A document opens with no reading time, no «Punto de vista», no Preparar card, and the panel closed (P5)

    @brief:document-views @id:docview-1
    Scenario: The Semilla opens in its Vista as DocSemilla draws it
      When the author chooses "Semilla" in Raíces
      Then «Vista · Texto» shows «Vista» pressed and the editor is not on screen
      And the Vista shows «La obra · Semilla» with «Actualizada el 3 oct», the season «Temporada 1», the title «Mareas de tinta» and the work in one sentence with its roots drawn as mentions
      And it shows «La pregunta de la temporada» with the question and where it is answered
      And it shows the two people with what each wants and fears, in the tones of their threads
      And «Lo que has decidido» reads «4 decididas · 1 propuesta», with a card per decision: decided with its day when the marker says one, «Se guarda para el final» with «la IA no lo adelanta», and the proposal with «Descartar» and «Decidir»
      And «De aquí salen» leads to «Escaleta», «Tono» and «2 personajes»
      And the screen shows no reading time, no «Punto de vista» and no Preparar card, and the panel is closed

    @brief:document-views @id:docview-2
    Scenario: «Texto» shows the editor, and the choice stays with that document
      Given the Semilla is open in its Vista
      When the author presses «Texto»
      Then the editor shows the Semilla's text with no Markdown symbols
      And choosing "Tono" opens the Tono in its Vista
      And choosing "Semilla" again shows its text, and «Vista» brings its Vista back
      And going from one document's Vista to another's never shows the text under the Vista

    @brief:document-views @id:docview-7
    Scenario: The practice guide opens in its Vista
      When the author chooses «Guía de práctica» in the space menu and creates the guide
      Then the guide shows in its Vista, its text under «Notas», and its editor is not on screen
      And «Texto» shows the guide's text in the editor

  @assumed
  Rule: Every change a view makes is a text edit of the author's own paragraph, through the engine's store with the revision check the editor uses, that changes only the paragraph it names: a press on a card opens its paragraph in place, ↵ or a press outside saves it, and Escape leaves it as it was (v1-spec.md, «Six gestures»); «Decidir» rewrites the proposal's marker as decided today; «Descartar» takes the paragraph out of the file only after the author confirms a question that shows its exact text

    @brief:document-views @id:docview-3
    Scenario: A decision is edited in place
      Given the Semilla is open in its Vista
      When the author presses the card «Solo lo que dicen las cartas», types « Y nada más.» at the end of its paragraph and presses ↵
      Then "zeed.md" holds that paragraph with the new words and every other byte as it was
      And the card shows the new text
      And when the author edits the card «La duda de Iris» the same way and presses outside it, the file holds that paragraph's new words too
      And when she presses Escape instead, the paragraph is as it was in the file and on the card, whatever a pause had saved

    @brief:document-views @id:docview-10
    Scenario: What is written in its place looks like the text it is
      Given the Semilla is open in its Vista
      When the author points at a paragraph
      Then a pencil shows over it
      And pressing the paragraph opens a field round its words, which stay where they were, with «↵ termina · Esc lo deja como estaba» under it, as ComoSeUsa draws «Escribir en su sitio»

    @brief:document-views @id:docview-4
    Scenario: «Decidir» and «Descartar» change only the proposal's paragraph
      Given the Semilla is open in its Vista
      When the author presses «Decidir» on the proposal «Iris Calloway, más cerca del faro»
      Then "zeed.md" holds that paragraph with «(decidido el 19 de diciembre de 2026)» in place of «(propuesta)», and every other byte as it was
      And its card shows «Decidido · 19 dic»
      And in a fresh space, «Descartar» on the same proposal asks first with the paragraph's exact text, the file unchanged until the author confirms, and then "zeed.md" holds every byte as it was without that paragraph

  @assumed
  Rule: What the Vista does not recognise stays as text at the end of the view, under «Notas», drawn as the author wrote it (headings, tables and lists formatted, never Markdown); nothing is lost or reordered in the file

    @brief:document-views @id:docview-5
    Scenario: An unrecognised paragraph is under «Notas»
      When the author opens the Semilla in its Vista
      Then «Notas» shows the paragraph «Aquí queda lo que se decidió de la temporada…» and the table, with no Markdown symbols
      And neither is drawn as a card

  @assumed
  Rule: The Semilla's Vista matches the design canvas, DocSemilla.dc.html and OscuroDocSemilla.dc.html, in place, sizes, type and colours

    @brief:document-views @id:docview-6
    Scenario Outline: The Semilla's Vista matches its board
      Given the app is in the <appearance> appearance with a 1440×900 web view
      When the author opens the Semilla in its Vista
      Then the hero, the question, the two people, the decision cards and the line at the foot match <board> in place from the hero's corner, sizes, type and colours

      Examples:
        | appearance | board                     |
        | light      | DocSemilla.dc.html        |
        | dark       | OscuroDocSemilla.dc.html  |

  @assumed
  Rule: A decision whose marker says no day shows the day the marker first appeared in the file's versions, «3 oct, del historial». It is read from the versions once for each revision of the file and kept under .vivarium/cache, which can be made again; with no version that settles it, the card says only «Decidido»

    @brief:document-views @id:docview-8
    Scenario: A decision with no day says the day of the versions
      Given the Semilla's decision «Solo lo que dicen las cartas» is marked «(decidido)», with no day, in a version of 3 October
      When the author opens the Semilla in its Vista
      Then that card reads «Decidido · 3 oct, del historial»
      And a decision whose marker says its day keeps that day, and a proposal says none

  @assumed
  Rule: Between the two people of the Semilla stands a paragraph that opens «En la temporada» and a number («En la temporada 1 era al revés»), drawn as the sign between them; the people chip opens the first of the people; and «Si una decisión cambia, Vivarium busca en la obra lo que la contradice» is said at the foot when the work's kit watches its decisions and one is decided

    @brief:document-views @id:docview-9
    Scenario: The sign between the two people, the people chip and the line about decisions
      Given the Semilla has a paragraph «En la temporada 1 era al revés.» between its two people
      When the author opens the Semilla in its Vista
      Then the sign between the two people reads «En la temporada 1 era al revés», and the paragraph is no note
      And «Si una decisión cambia, Vivarium busca en la obra lo que la contradice» stands at the foot of the Vista
      When the author presses the chip «2 personajes»
      Then the first of the people opens

