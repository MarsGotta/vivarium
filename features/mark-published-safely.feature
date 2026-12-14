Feature: Marking a part as published without losing anything

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And part 2 of chapter 5 is a draft of 410 words that holds two dialogue lines opening with "-" instead of "—" and one pair of straight quotes "\"el Faro\""
    And the space is a git repository with no uncommitted changes

  @assumed
  Rule: Marking as published keeps what the author typed and has not been saved yet, writing those words and the mark in one write, so the file holds both or neither

    @brief:mark-published-safely @id:publish-7
    Scenario: Marking published right after typing keeps the new words
      Given today is 9 December 2026
      And the author typed the word "Fin." at the end of the last paragraph of part 2 less than 2 seconds ago
      When the author presses "Marcar como publicada" in the publish dialog
      Then "part-2.md" holds the typed "Fin.", "status: stable" and "x-vivarium-published: 2026-12-09"
      And 2 seconds later, with no more typing, "part-2.md" still holds all three

  @assumed
  Rule: The navigator shows a part as published only once its file holds the mark, and after a failed write, pressing again writes the words and the mark together

    @brief:mark-published-safely @id:publish-8
    Scenario: When the part cannot be written, nothing says it was published
      Given the author typed the word "Fin." at the end of the last paragraph of part 2 and then opened the publish dialog, all less than 2 seconds ago
      And the folder "ch-05-iris" that holds "part-2.md" is set to become read-only once Vivarium has read "part-2.md" to write the confirmation and before it writes, so the file can be neither replaced nor changed
      When the author presses "Marcar como publicada" in the publish dialog
      Then "part-2.md" is byte for byte as it was, with neither "Fin." nor "x-vivarium-published", and at no moment did it hold one without the other
      And the editor still shows the typed "Fin."
      And the dialog stays open and says "No se ha podido guardar la parte (II). No se ha marcado como publicada."
      And the navigator does not show part 2 as "publicada" and the title bar still offers "Marcar como publicada"

    @brief:mark-published-safely @id:publish-19
    Scenario: Pressing again once the part can be written marks it, with the words still unsaved
      Given today is 9 December 2026, and publish-8 has just happened: its write failed and the same publish dialog is still open, saying "No se ha podido guardar la parte (II). No se ha marcado como publicada."
      And the folder "ch-05-iris" is writable again, and the author has typed nothing more
      When the author presses "Marcar como publicada" in that same dialog again
      Then "part-2.md" holds "Fin.", "status: stable" and "x-vivarium-published: 2026-12-09", each once, and every other byte is as it was before the first press
      And at no moment since the first press did "part-2.md" hold "Fin." without "x-vivarium-published: 2026-12-09"
      And the dialog closes, and the navigator shows part 2 marked "publicada"

  @assumed
  Rule: Marking as published never writes over a change another program made after the dialog opened, even one that lands while the confirmation is being written: when the author also has words not yet saved, it writes nothing, says so, and leaves both versions to the choice of which one to keep

    @brief:mark-published-safely @id:publish-10
    Scenario: Words not yet saved and a change from another program, so marking writes nothing
      Given today is 9 December 2026
      And the author typed the word "Fin." at the end of the last paragraph of part 2 and then opened the publish dialog, all less than 2 seconds ago
      And while the dialog is open, another program added the line "Nota al margen." at the end of "part-2.md"
      When the author presses "Marcar como publicada" in the publish dialog less than 2 seconds after typing "Fin."
      Then "part-2.md" holds exactly the bytes the other program left
      And the dialog stays open and says "La parte (II) ha cambiado fuera de Vivarium. No se ha marcado como publicada."
      And the navigator does not show part 2 as "publicada" and the title bar still offers "Marcar como publicada"
      And 2 seconds later, with no more typing, "part-2.md" still holds exactly the bytes the other program left and the editor still shows the typed "Fin."

    @brief:mark-published-safely @id:publish-17
    Scenario: A change from another program lands while the confirmation is being written, with words not yet saved
      Given today is 9 December 2026
      And the author typed the word "Fin." at the end of the last paragraph of part 2 and then opened the publish dialog, all less than 2 seconds ago
      And another program is set to add the line "Nota al margen." at the end of "part-2.md" once Vivarium has read the file to write the confirmation and before it writes
      When the author presses "Marcar como publicada" in the publish dialog less than 2 seconds after typing "Fin."
      Then "part-2.md" holds exactly the bytes the other program left, with neither "Fin." nor "x-vivarium-published"
      And the dialog stays open and says "La parte (II) ha cambiado fuera de Vivarium. No se ha marcado como publicada."
      And 2 seconds later, with no more typing, "part-2.md" still holds exactly those bytes, the editor still shows the typed "Fin.", and Vivarium asks which version to keep, showing both

  @assumed
  Rule: Marking a part that is already published keeps its publication as it stands: its first date, or no date when it has none, even when it became published while the dialog was open; marking it again writes nothing

    @brief:mark-published-safely @id:publish-11 @assumed
    Scenario: A published part offers no second marking and keeps its first day; nothing is written
      # Assumed from the owner's real-novel test of 2026-12-12: a published part never offers «Marcar como publicada…».
      # Decided on 13 December (PropBarra `publicada`, PropEstados «Parte publicada»): a published part's bar holds only what is
      # left to do with it, «Copiar para publicar» beside «Revisar», with no «Comprobar»; its state is a «Publicada» badge with
      # the day it came out, short, before the reading time.
      Given part 2 was marked published on 9 December 2026 and today is 12 December 2026
      When the author opens part 2
      Then the title bar offers «Copiar para publicar», and neither the title bar nor its «⋯» menu offers «Marcar como publicada» or a change of state
      And the header shows the «Publicada» badge and «mié 9 dic» before the reading time
      And "part-2.md" is byte for byte as it was and still reads "x-vivarium-published: 2026-12-09"
      And the navigator still shows part 2 marked "publicada"

    @brief:mark-published-safely @id:publish-16 @assumed
    Scenario: A stable part with no day stays published and shows «Publicada» without a day
      # Assumed from the owner's real-novel test of 2026-12-12: a published part never offers «Marcar como publicada…».
      # Decided on 13 December (PropBarra `publicada`): the bar of a published part has no «Comprobar» and no marking.
      Given today is 9 December 2026 and the front matter of "part-2.md" reads "status: stable" with no "x-vivarium-published" line
      When the author opens part 2
      Then the title bar offers «Copiar para publicar», and neither the title bar nor its «⋯» menu offers «Marcar como publicada» or a change of state
      And the header shows the «Publicada» badge with no day
      And "part-2.md" still has no "x-vivarium-published" line, and every file of the space is byte for byte as it was
      And the navigator shows part 2 marked "publicada"

    @brief:mark-published-safely @id:publish-18
    Scenario: Another program marks the part published while the dialog is open
      Given today is 9 December 2026, the author has typed nothing in part 2 since opening the space, and the publish dialog of part 2 is open
      And another program then changed the front matter of "part-2.md" to "status: stable" and "x-vivarium-published: 2026-12-08"
      When the author presses "Marcar como publicada" in the publish dialog
      Then "part-2.md" is byte for byte as the other program left it, and still reads "x-vivarium-published: 2026-12-08"
      And the navigator shows part 2 marked "publicada" and the title bar does not offer "Marcar como publicada"

  @assumed
  Rule: The publish dialog matches the design canvas, except that version 1 shows part 2's own reading time and count of open comments where the drawings show theirs, and only the lines that work

    @brief:mark-published-safely @id:publish-12
    Scenario: The publish dialog looks as drawn over the editor, in light and dark
      Given the window is 1440 by 900 points, part 2 is open in the editor and two comments on part 2 are open
      When the author presses "Marcar como publicada" in the title bar
      Then the publish dialog and the veil it lays over the window match "design/canvas/Publicar.dc.html" in light and "design/canvas/OscuroPublicar.dc.html" in dark in layout, spacing, sizes, type, colors, icons and copy
      And where the drawings show their own reading time and count of open comments, the dialog shows, in the same place and style, "Unos 2 minutos de lectura" and "Quedan 2 comentarios abiertos. No bloquean nada."
      And under "Al marcarla" it shows the line about the cycle close, with the line about facts going from draft to firm waiting for a later change
