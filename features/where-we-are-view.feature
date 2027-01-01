Feature: «Dónde estamos» as a view
  Cuaderno › Dónde estamos draws the work's state as the board DocDonde does (spec P19): what is to be written today with
  «Seguir escribiendo», the run of the work, the delivery calendar, what came out and what was decided this week, what is
  pending and the note the last session closed with. Everything is read from the work's files and versions, or recognised
  in «where-we-are.md», on the author's own clock; nothing is asked of a model and nothing is written. On 19 December 2026
  the author chose that this one page also shows the words written against the usual length, the parts published this
  week, the pace and the buffer, said calmly. What the view does not use of the text sits under «Notas».

  Background:
    Given Tidewater with four episodes: the first two out between Wednesday 9 and Sunday 13 December, part (I) of chapter 5
      planned for today with 1,240 words, and one part a day planned until the 17th
    And a decision of the 12th that part (I) of chapter 5 still contradicts, an open thread, the practice guide's «Ahora»
    And «where-we-are.md» with a dated paragraph of Monday 14 and a paragraph with no mark
    And a cycle close versioned on Monday 14 December at 23:40
    And the clock is Tuesday 15 December 2026 at 10:00

  @brief:where-we-are-view @id:where-view-1
  Scenario: Every row of the board shows, computed from the work, and nothing is written
    When the author opens Cuaderno › Dónde estamos
    Then the view says «Martes 15 de diciembre» and «la última, lun 14 dic a las 23:40»
    And «Hoy toca» names «5 (I) · Iris», its plan's sentence, «1.240 de unas 2.500 palabras», «Seguir escribiendo» and «Preparar la parte»
    And «La temporada» draws four episodes by shape with the third the current one, «5 de 8 partes publicadas» and «Abrir la escaleta»
    And «Esta semana» says «5 partes en 4 días» and «A este ritmo» says «Bajamar sale el 19 de diciembre»
    And the calendar says «Una parte al día hasta el 17» and «Sin colchón: vas al día», with the days from the 9th to the 17th
    And «Desde el miércoles 9» lists what came out and what was decided, newest first
    And the pending rows name the decision, the open thread and what the author practises, and the note says «tu nota al cerrar ayer»
    And no file of the author changed

  @brief:where-we-are-view @id:where-view-2
  Scenario: «Seguir escribiendo» opens the part to write today
    When the author opens Cuaderno › Dónde estamos
    And presses «Seguir escribiendo»
    Then the editor shows part (I) of chapter 5 and the view is gone

  @brief:where-we-are-view @id:where-view-3
  Scenario: «Preparar la parte» opens the part with its Preparar card unfolded
    When the author opens Cuaderno › Dónde estamos
    And presses «Preparar la parte»
    Then the editor shows part (I) of chapter 5 with the Preparar card unfolded

  @brief:where-we-are-view @id:where-view-4
  Scenario: A paragraph the view does not recognise sits under «Notas», and the close note is not repeated there
    When the author opens Cuaderno › Dónde estamos
    Then «Notas» holds «Una línea suelta que nadie ha marcado.» after the other paragraphs, in the order of the file
    And the dated paragraph used as the close note is not under «Notas»

  @brief:where-we-are-view @id:where-view-5
  Scenario: «Hoy toca» does not repeat who tells the part when its title already says it
    Given the part to write today is titled «La cena de Iris» and Iris tells it
    When the author opens Cuaderno › Dónde estamos
    Then «Hoy toca» says «Iris» once

  @brief:where-we-are-view @id:where-view-8
  Scenario: Something pending is told at the right, and «Abrir» goes there
    When the author opens Cuaderno › Dónde estamos
    And presses «Decisiones por llevar al texto»
    Then the detail at the right says where they are, the sentence that contradicts the decision and «Abrir», and the view stays
    And Escape or its cross closes it
    And «Abrir», a double click or ⌘↵ opens the decisions of the Cuaderno
    And ⌘[ comes back to the view with the same thing chosen

  @brief:where-we-are-view @id:where-view-9
  Scenario: A day of the calendar tells what came out and what is planned
    When the author opens Cuaderno › Dónde estamos
    And presses Sunday the 13th
    Then the detail says «Salieron 2 (II) y 2 (III).», with a way to open each
    And a day with nothing out says «No salió nada.», and a day to come says «Toca 5 (II).»
    And a double click on a day opens its part

  @brief:where-we-are-view @id:where-view-10
  Scenario: The note the last session closed with is written in its place
    When the author opens Cuaderno › Dónde estamos
    And presses the note, adds « Y lo del farol.» and presses ↵
    Then "where-we-are.md" holds the note with those words and every other byte as it was
