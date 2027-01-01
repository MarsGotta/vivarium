Feature: The Tono and the Guía de práctica as views (P19, DocTono, DocGuia)

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater", its roots from "fixtures/roots", Iris telling chapter 5 and Nora its second part
    And the work's "tone.md" and the space's practice guide and practice log are written in the shapes their views recognise, in invented text
    And one part of the work holds one pair of straight quotes
    And the space is a git repository whose author identity is set, and today is 19 December 2026

  @assumed
  Rule: The Tono's Vista shows how the work sounds as DocTono draws it: its three layers (this work, the author's voice, the craft; the one above wins), four dials with their two ends and the author's sentence, one card per head that tells the work with its example, and the lists of what it does and never does. A dial's place is written in its own paragraph, «(3 de 10)» after its name; with none the dial is empty with «Añadir», never a guessed place. Beside a «nunca» rule that names a deterministic check of Comprobar stands how many findings Comprobar reports for it across the work; a rule that names none has no number

    @brief:tone-and-guide-views @id:tone-view-1
    Scenario: The Tono opens in its Vista with its layers, dials, heads and lists
      When the author chooses "Tono" in Raíces
      Then the Vista shows «La obra · Tono» with «Actualizado el 4 oct» and «Cómo suena Tidewater»
      And the three layers, «Esta obra» current, «Tu voz» and «El oficio» leading to their pages
      And «Distancia» at 3 and «Lo dicho y lo callado» at 8, each with its two ends and its sentence
      And «Ritmo», whose paragraph writes no place, and «Humor», which has no paragraph, empty with «Añadir»
      And a card for Iris Calloway in the first thread tone with her two lines and her example as it is written, with no marks around it, and one for Nora in the second with «Proponer un ejemplo» and «El ejemplo lo propone la IA y lo apruebas tú»
      And «Sí» with its two rules, and «Nunca» with «1 aviso» beside the rule about straight quotes and no number beside the rule that names no check
      And what the Vista does not recognise stays under «Notas»

    @brief:tone-and-guide-views @id:tone-view-2
    Scenario: Dragging a dial rewrites only its marker
      Given the Tono is open in its Vista
      When the author drags «Distancia» to 7
      Then "tone.md" holds «(7 de 10)» in place of «(3 de 10)» and every other byte as it was
      And «Añadir» on «Humor» opens a new paragraph in place after the last dial's, and what she writes is saved as «**Humor.** …»

    @brief:tone-and-guide-views @id:tone-view-4
    Scenario: Pointing at a dial says the author's sentence at that point
      Given the Tono is open in its Vista
      When the author points at the track of «Distancia»
      Then a card says «Distancia», «Pegada a quien mira. Nunca sabe más que ella.» and «3 de 10»
      And pointing at «Humor», which has no paragraph, says nothing

  @assumed
  Rule: A head with no example offers «Proponer un ejemplo»: the AI, through its own run and tool, proposes exactly one paragraph to go right after the head's; anything else is refused and never shown. The card shows the exact text, and «Aceptar» writes it through the store; «Descartar» sets it aside

    @brief:tone-and-guide-views @id:tone-view-3
    Scenario: The AI proposes an example and the author accepts it
      Given the Tono is open in its Vista with Claude Code connected
      When the author presses «Proponer un ejemplo» on Nora's card
      Then the card shows the exact paragraph the AI proposed, with «Aceptar» and «Descartar», and the proposal of two paragraphs is refused and never shown
      And "tone.md" is unchanged until she accepts
      When she presses «Aceptar»
      Then "tone.md" holds the paragraph right after Nora's, and the card shows it as her example

  @assumed
  Rule: The guide's Vista shows what is practised now with its examples and in how many of the last parts the practice log names it (hidden when it names it in none), what else is practised, a reader's words with who and when and «Añadir lo que te dicen», «Antes de publicar, mírate esto», which also shows in Revisar, and «Lo que ya tienes» with each thing's state and months. «Dar por asentado» asks first, then moves only that thing's paragraphs to «Lo que ya tienes» with its days; a tick of the list is a tick in the guide's text. Every change is one write of the guide through the store

    @brief:tone-and-guide-views @id:guide-view-1
    Scenario: The guide opens in its Vista as DocGuia draws it
      When the author chooses «Guía de práctica» in the space menu
      Then the Vista shows «Ahora practicas · desde el 24 nov», «Subtexto en el diálogo», its sentence and «Así no» and «Así sí»
      And «Lo trabajaste en 2 de las últimas 4 partes» with four squares, two of them full
      And «También · desde el 2 dic» with «Cerrar antes» and «1 de 4»
      And the reader's words with «Una lectora, sobre 2 (I) · 26 nov» and «Añadir lo que te dicen»
      And the list before publishing with its first item ticked
      And «Lo que ya tienes» with the two things in course and the two settled with their months

    @brief:tone-and-guide-views @id:guide-view-2
    Scenario: «Dar por asentado» moves only that thing's paragraphs
      Given the guide is open in its Vista
      When the author presses «Dar por asentado»
      Then a question names «Subtexto en el diálogo» and the guide is unchanged
      When she confirms
      Then the guide holds its three paragraphs at the top of «Lo que ya tienes», its marker «(asentado del 24 de noviembre al 19 de diciembre de 2026)», and every other byte as it was

    @brief:tone-and-guide-views @id:guide-view-3
    Scenario: The list before publishing shows in Revisar
      Given a part is open and Claude Code is connected
      When the author presses «Revisar»
      Then the dialog shows «Antes de publicar, mírate esto» with the guide's three items and their ticks
      And ticking the second there ticks it in the guide's text, and nothing else changes

    @brief:tone-and-guide-views @id:guide-view-4
    Scenario: A square of the trace says which entry of the log it is
      Given the guide is open in its Vista
      When the author points at a square
      Then a card says the day of that entry, what it notes and whether «Subtexto en el diálogo» was worked on in it
      And with the keyboard the arrows go from one square to the next, each with its card

  @assumed
  Rule: Dónde estamos's «Notas» are the shared «Notas» of every view: a press edits a note in place, saved through the store

    @brief:tone-and-guide-views @id:where-notes-1
    Scenario: A note of Dónde estamos is edited in place
      Given Cuaderno › Dónde estamos is open
      When the author presses the note «Una línea suelta que nadie ha marcado.», adds « Y otra más.» and presses ↵
      Then "where-we-are.md" holds the note with those words and every other byte as it was
