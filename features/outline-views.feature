Feature: The Escaleta as a view: Recorrido, Tablero and the outline in each kit (P19)

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" laid out by "fixtures/outline-views": a serial of four episodes in invented text, the first two published, the third being written and the fourth still to write
    And its chapters say who tells them, its eves are told by Marta, Tomás and nobody yet, and two of its roots are threads
    And its "outline.md" says the work in one sentence, three reading rules under «Cómo leerla», one paragraph per part with the part in its bold lead, and what is kept for the end
    And the second part of chapter 5 is where the author resumes, and today is 19 December 2026

  @assumed
  Rule: The Recorrido draws the work's stations left to right by the kit's axis (the story's date for a serial) with «Estás aquí» on the one being written; under each, aligned, its chapters coloured by point of view, who tells its eve or «sin decidir», the lines the author chooses and its parts by state (shape, not colour); everything comes from the tree, the outline's text and the roots, and nothing is written

    @brief:outline-views @id:outline-view-1
    Scenario: The Recorrido shows the stations, «Estás aquí», the chapters by point of view and the parts by state
      When the author opens «Escaleta» at the head of Ramas
      Then it opens in its Vista with the title «Escaleta» and the work in one sentence, its names with no mark
      And it says «Publicado 8 de 13 partes»
      And the stations read «Primera marea», «El pregón», «La fiesta» and «El temporal» on 3, 6, 11 and 20 October, the first two full, the third half with «Estás aquí», the fourth empty
      And the chapters read «1 · N», «2 · I», «3 · N», «4 · I», «5 · I», «6 · N» and «7 · I» in Nora's and Iris's tones, as the legend says
      And the eves read «Marta», «Tomás», «sin decidir» and nothing
      And the parts of each station are full, half or empty by their state
      And no file of the work changed

    @brief:outline-views @id:outline-view-2
    Scenario: The author picks which threads the Recorrido draws
      Given the Recorrido draws «Nora», «Las cartas», «La subasta» and «Iris», and «Hilos que se ven · 4»
      When the author picks «Marta» and leaves «Nora» in «Hilos que se ven»
      Then the Recorrido draws «Las cartas», «La subasta», «Iris» and «Marta», and «Hilos que se ven · 4»
      And a key at «El temporal» says what the outline keeps for the end about «Iris»

    @brief:outline-views @id:outline-view-3
    Scenario: The open station shows its parts one by one, and its reading rules fold
      When the author opens «El pregón» in the Recorrido
      Then below it «Episodio 2 · El pregón» reads «6 oct · 3 partes»
      And its cards read «Víspera · Tomás», «3 (I)» and «4 (I)», each with who tells it, its line from the outline and «Publicada»
      And «Cómo leerla · 3 reglas» unfolds the outline's three reading rules

    @brief:outline-views @id:outline-view-10
    Scenario: A press on what happens in a part writes in it where it is
      Given the Recorrido is open on «La fiesta»
      When the author presses the summary of «5 (II)», writes « No» at its end and presses Escape
      Then "outline.md" is as it was
      When the author presses it again, writes « Llueve.» at its end and presses ↵
      Then "outline.md" holds that paragraph with « Llueve.» and every other byte as it was
      And a double click on the eve's card, which the outline says nothing about, opens the eve in the editor

  @assumed
  Rule: The Tablero is a second view of the same document: a column per station with its eve and parts as cards, coloured by point of view, the published ones hidden on request; dragging a part, or ⌥↑ and ⌥↓, moves it through the tree's own move, and when the move breaks the story's chronology, by the days the text already says, Vivarium asks what happens with its date once it lands

    @brief:outline-views @id:outline-view-4
    Scenario: The Tablero shows a column per station
      When the author presses «Mover partes en el Tablero»
      Then it shows four columns, «1 Primera marea 4 partes» to «4 El temporal 1 parte», each with «Añadir parte»
      And each column shows its eve's card and its parts' cards, each with who tells it in its name and its line, or «Sin resumen todavía.»
      And «Ocultar publicadas» hides the published cards and the episodes that are published whole

    @brief:outline-views @id:outline-view-5
    Scenario: A drag that keeps the chronology moves the part at once
      Given the Tablero is open
      When the author drags «Parte (III)» of chapter 5 before «Parte (II)»
      Then no question is asked and the part's file now comes before the other in the chapter

    @brief:outline-views @id:outline-view-6
    Scenario: A drag that breaks the chronology moves at once and asks about the date, and «Deshacer» leaves every file as it was
      Given the Tablero is open
      When the author drags «Parte (III)» of chapter 5, which happens on 12 October, to the foot of «El temporal»
      Then Vivarium says the part happens on 12 October 1986, before «El temporal» starts on 20 October
      And «Deshacer» leaves every file of the work as it was
      And dragging it again and pressing «Listo» leaves its file in chapter 7

    @brief:outline-views @id:outline-view-7
    Scenario: ⌥↓ on a part's card moves it as in the navigator
      Given the Tablero is open
      When the author focuses «Parte (II)» of chapter 5 and presses ⌥↓
      Then the part moves after «Parte (III)» with no question, since neither breaks the chronology

  @assumed
  Rule: The kit's data decides what the outline is called, what its stations and lines are and its three state words, and the author can rename it in Ajustes de la obra; the name is kept in the work's own settings file and every place that names the outline reads it

    @brief:outline-views @id:outline-view-8
    Scenario: A book of poems shows its «Índice» with its own lines
      Given a work «Casa de sal» of the Poemario with two collections, its poems published and still to write, and the motifs «La ventana» and «El frío»
      When the author opens «Índice» at the head of Ramas
      Then the Recorrido reads «Índice», «Colecciones en orden de lectura», «terminado», «en revisión» and «por escribir»
      And it draws the motifs «La ventana» and «El frío» as its lines, and no point of view

    @brief:outline-views @id:outline-view-9
    Scenario: The rename shows everywhere
      When the author writes «Mapa de mareas» in «Nombre de la escaleta» in Ajustes › Tipos and saves it
      Then the work's settings file keeps the name
      And the lateral, the title bar, the Recorrido's title and its line on top read «Mapa de mareas»
      And Dónde estamos offers «Abrir «Mapa de mareas»» where it said «Abrir la escaleta»

  @assumed
  Rule: A reading rule that holds a turning word of the kit («giro», «punto de giro»), names a part of the work («3 (I)») and has a thread or person for its lead keys that line at the part's station, with the sentence said as written; what is kept for the end keeps its own key

    @brief:outline-views @id:outline-view-11
    Scenario: A reading rule names a turning point of a thread
      Given the outline's «Cómo leerla» holds «La subasta. Punto de giro en 3 (I): nadie puja ya.»
      When the author opens the Escaleta
      Then the line «La subasta» has a key at the station that holds part 3 (I), whose tooltip reads «Punto de giro en 3 (I): nadie puja ya»
      And the key of what is kept for the end about Iris still says «Se guarda para el final»

