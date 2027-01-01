Feature: The author's voice grows from what they accept and mark as their own

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository whose author identity is set, with no uncommitted changes
    And the clock reads Wednesday 9 December 2026 at 22:30
    And Claude Code is installed and reports, when asked, that it is signed in

  Rule: Marking a paragraph as "this is it" adds it to the ideal voice with its work and its date, in the author space, and changes nothing else

    @brief:author-voice @id:voice-1
    Scenario: Marking a paragraph of part 2
      Given part 2 is open in the editor and the space holds no voice yet
      When the author selects the first paragraph of part 2 and chooses "Esto es" in the selection bar
      Then the screen says "Añadido a tu voz ideal"
      And "voice/ideal/narrative.md" holds that paragraph exactly, quoted, with "Tidewater · Ep. 3 · Cap. 5 · (II) · 2026-12-09" under it
      And "voice/log.md" ends with one dated line saying that the passage was marked
      And "voice/index.md" exists, and every file of the work is byte for byte as it was
      When the author marks the same paragraph again
      Then "voice/ideal/narrative.md" holds it once and "voice/log.md" has no new line

  Rule: "Tu voz" shows what the voice files hold: the current voice for each kind of writing, the ideal voice with what the author declares and the marked passages, the distance between the two with examples, and the dated log

    @brief:author-voice @id:voice-2
    Scenario Outline: The voice screen shows the voice as drawn, in <appearance>
      Given the space holds the voice files of the drawing "design/canvas/Voz.dc.html"
      And the appearance is <appearance> and the window is 1440 by 900 points
      When the author chooses "Tu voz" in the library
      Then the screen shows "Tu voz" and "Sale de lo que escribes y de lo que aceptas como tuyo. Es común a todos tus árboles; cada árbol añade su tono.", with no "Pulir mi voz" switch, which lives only in Ajustes › Voz (13 December decision)
      And under "Voz actual" and "Ficción por entregas" it shows the four traits of the current voice, each with its check
      And under "Voz ideal" it shows what the author declares and the newest marked passage, with "Esto es · 5 (II)" while its part still says it, and "Ver los 2 pasajes"
      And under "La distancia" it shows "Explicar después del gesto" with its example, "con las manos hundidas en el chaquetón" and ", como hacía su padre," struck out, and "Ep. 3 · Cap. 5 · (II)", and under "Registro" the three dated lines, newest first, "2 dic", "21 nov" and "14 nov"
      And it matches its drawing in "<drawing>" in layout, spacing, sizes, type, colors, icons and copy
      And of what the drawing shows, it lacks only the notice "1 propuesta del último cierre", which the close decides, and the count "4 veces en el capítulo 5 · baja desde el 4", which is replaced by where the example is

      Examples:
        | appearance | drawing                          |
        | light      | design/canvas/Voz.dc.html        |
        | dark       | design/canvas/OscuroVoz.dc.html  |

  Rule: The author edits the voice by hand, and every edit is written through the store with its line in the log

    @brief:author-voice @id:voice-3
    Scenario: Editing the traits and what is declared, and turning polishing on and off in Ajustes
      Given the space holds the voice files of the drawing, with "Polish my voice" on, and "Tu voz" is open
      When the author presses "Editar" under "Voz actual", replaces the traits with "Diálogo con raya.\nObjetos que vuelven." and presses "Guardar"
      Then "voice/current/narrative.md" holds exactly those two traits, as list items, and its other lines are as they were
      And "voice/log.md" ends with a dated line for the trait added and a dated line for each trait removed
      When the author presses "Editar" under "Voz ideal", writes "Que el final no se explique." and presses "Guardar"
      Then "voice/ideal/narrative.md" declares that text and still holds both marked passages, byte for byte
      When the author turns "Pulir mi voz" off in Ajustes › Voz, the only place it lives (13 December decision)
      Then ".vivarium/space.json" holds the choice and Ajustes shows the switch off

  Rule: At a cycle close the agent proposes voice changes quoting passages of the part, and the author accepts or rejects them like the other proposals; with "Polish my voice" off it proposes nothing toward the ideal voice

    @brief:author-voice @id:voice-4
    Scenario: The close proposes a trait and a gap, quoting the part
      Given the space holds the voice files of the drawing, with "Polish my voice" on
      And the agent's close also proposes the trait "Cortas la explicación después del gesto." toward the current voice and the gap "Explicar después del gesto" toward the ideal one, quoting "con las manos hundidas en el chaquetón, y Nora contaba" from part 2, and a trait quoting a passage that is not in part 2
      When the author marks part 2 as published
      Then the cycle close shows, under "Voz", "Cortas la explicación después del gesto." with "Cita: «con las manos hundidas en el chaquetón, y Nora contaba»" and "Explicar después del gesto", each with "Aceptar" and "Rechazar" and no "Editar", pending
      And the invented quote was refused to the agent and the repeated trait left one card, and the agent read both voices and that polishing is on
      And every file of the voice is byte for byte as it was
      When the author presses "Aceptar" on the trait
      Then "voice/current/narrative.md" holds that trait after the four it had, and no other byte of it changed, and "voice/log.md" ends with a dated line for it
      And ".vivarium/decisions.jsonl" ends with one entry saying that Claude proposed that trait for "voice/current/narrative.md" and the author accepted it
      When the author presses "Rechazar" on the gap and gives "Es mi estilo" as the reason
      Then every file of the voice is as the acceptance left it, and ".vivarium/decisions.jsonl" ends with one entry saying that the author rejected it, with that reason

  Rule: Nothing in the voice changes without the author: looking at it, leaving a close for later and a close with polishing off write nothing, and with "Polish my voice" off nothing is proposed toward the ideal voice

    @brief:author-voice @id:voice-5
    Scenario: Polishing off, a close left for later and the screen leave the voice as it was
      Given the space holds the voice files of the drawing, with "Polish my voice" off
      And the agent's close proposes a trait and a gap as in voice-4
      When the author opens "Tu voz" and leaves it
      Then every file of the space outside ".vivarium/" is byte for byte as it was
      When the author marks part 2 as published
      Then the agent was told its proposal toward the ideal voice is refused, and the cycle close shows the trait under "Voz" and no "Explicar después del gesto"
      When the author presses "Ahora no"
      Then every file of the voice is byte for byte as it was, and ".vivarium/close/" holds the trait proposal, pending

  Rule: The voice files are the author's data and belong in versions like their text

    @brief:author-voice @id:voice-6
    Scenario: A marked passage reaches a version with the other voice files that changed
      Given the space keeps versions and the pause is short
      And part 2 is open and the space holds the voice files of the drawing
      When the author marks the first paragraph of part 2 as "this is it" and types nothing for a pause
      Then the engine records one new version holding "voice/ideal/narrative.md" and "voice/log.md" and no other file
      And "git status" in the space shows no change left in "voice/"

  Rule: A work that already uses the folder name "voice" stays a work, and the voice is never written into it

    @brief:author-voice @id:voice-7
    Scenario: A work called "voice" keeps its place in the library and the voice is not kept there
      Given the space holds a work in the folder "voice", with its own "index.md", next to Tidewater
      And part 2 of Tidewater is open
      When the author chooses "Tu voz" in the library
      Then the screen says "Tu voz no se puede guardar ahora: ya hay un árbol en la carpeta «voice». Si le cambias el nombre, Vivarium podrá guardarla."
      When the author marks the first paragraph of part 2 as "this is it"
      Then the screen says "No se pudo añadir a tu voz ideal."
      And every file of the space outside ".vivarium/" is byte for byte as it was, and the work in "voice" is still listed in the library

  Rule: An empty voice explains itself and every button works (owner's report of 2026-12-11: "Editar" did nothing on an empty voice and nothing said how the voice fills)

    @brief:author-voice @id:voice-8
    Scenario: Editing an empty voice by hand
      Given the space holds no voice files
      When the author opens "Tu voz" and presses "Editar" under "Voz actual"
      Then a field opens, empty, and the author writes "Diálogo con raya." and presses "Guardar"
      And "voice/current/narrative.md" holds that trait as a list item and "voice/log.md" has its dated line
      When the author presses "Editar" under "Voz ideal", writes "Que el final no se explique." and presses "Guardar"
      Then "voice/ideal/narrative.md" declares that text

    @brief:author-voice @id:voice-9
    Scenario: An empty voice says what each column holds and how it fills
      Given the space holds no voice files
      When the author opens "Tu voz"
      Then under "Voz actual" a calm sentence says it grows from what the author writes and accepts as theirs at a close, and that its traits can be written with "Editar"
      And under "Voz ideal" a sentence says it holds what the author declares and the passages marked "Esto es" in the editor, with the action "Escribir mi voz ideal"
      And under "La distancia" a sentence says it appears once both voices exist, from a close
      And the title is followed by a line on how the screen works, and the way back to the library is on screen
      When the author presses "Escribir mi voz ideal"
      Then the field opens, empty
      And the empty states are laid out inside their columns in the light and the dark appearance, with no counter and no pressure
