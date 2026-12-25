Feature: Marking a part as published

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And part 2 of chapter 5 is a draft of 410 words that holds two dialogue lines opening with "-" instead of "—" and one pair of straight quotes "\"el Faro\""
    And the space is a git repository with no uncommitted changes

  Rule: Nothing in the check blocks publishing; the summary only counts what is open

    @brief:mark-published @id:publish-1
    Scenario: The summary counts open findings per label
      Given the check of part 2 found its three norm slips, all open, and the end of the check panel shows "Norma 3" and no other count
      And the author then replaced the straight quotes around "el Faro" with «» by hand and stopped typing for 2 seconds
      When the author presses "Comprobar" again
      Then the end of the check panel shows "Norma 2" and no other count
      And the foot of the check panel says only "Nada bloquea: publicas cuando quieras.", and "Marcar como publicada" stays in the bar (13 December decision, PropComprobar)

    @brief:mark-published @id:publish-2
    Scenario: Confirming with every finding still open marks the part published
      Given today is 9 December 2026 and the check of part 2 found its three norm slips, all open
      And the author opened the publish dialog with "Marcar como publicada…" at the end of the check panel
      When the author presses "Marcar como publicada" in the publish dialog
      Then the front matter of "part-2.md" reads "status: stable" and "x-vivarium-published: 2026-12-09"
      And the three norm slips are still open, and the end of the check panel still shows "Norma 3"

  Rule: Marking a part as published records it in the part's own file and changes nothing else

    @brief:mark-published @id:publish-3
    Scenario: Marking part 2 as published on 9 December 2026
      Given today is 9 December 2026
      When the author presses "Marcar como publicada" in the publish dialog
      Then the front matter of "part-2.md" reads "status: stable" and "x-vivarium-published: 2026-12-09"
      And every other byte of "part-2.md" and every other file of the space is as it was
      And the navigator shows part 2 marked "publicada" and the title bar no longer offers "Marcar como publicada"

    @brief:mark-published @id:publish-4
    Scenario: Cancelling the dialog changes nothing
      When the author opens the publish dialog and presses "Cancelar"
      Then every file of the space is byte for byte as it was

    @brief:mark-published @id:publish-5
    Scenario: The dialog tells the truth about open comments
      Given two comments on part 2 are open
      When the author opens the publish dialog
      Then it says "¿Marcar la parte (II) como publicada?", "Vivarium no publica por ti. Hazlo donde sueles publicar y vuelve aquí para marcarla." and "Quedan 2 comentarios abiertos. No bloquean nada."
      And it shows "Unos 2 minutos de lectura"

    @brief:mark-published @id:publish-14
    Scenario: With every comment resolved the dialog leaves out the comment line under "Al marcarla"
      Given the two comments on part 2 are both resolved
      When the author opens the publish dialog
      Then it says "¿Marcar la parte (II) como publicada?" and "Vivarium no publica por ti. Hazlo donde sueles publicar y vuelve aquí para marcarla."
      And under "Al marcarla" it shows the cycle close line and no line about comments

  @assumed
  Rule: The mark is dated the day the author confirms, and written into the part's file as it stands at that moment

    @brief:mark-published @id:publish-13
    Scenario: Another program changes part 2 while the publish dialog is open
      Given today is 9 December 2026, the author has typed nothing in part 2 since opening the space, and the publish dialog of part 2 is open
      And another program then adds the line "La marea ya cubría el muelle." at the end of "part-2.md", and the editor shows it
      When the author presses "Marcar como publicada" in the publish dialog
      Then "part-2.md" still ends with the line "La marea ya cubría el muelle." and its front matter reads "status: stable" and "x-vivarium-published: 2026-12-09"
      And every other byte of "part-2.md" is as the other program left it, and every other file of the space is as it was
      And the editor still shows "La marea ya cubría el muelle." and the navigator shows part 2 marked "publicada"

  @assumed
  Rule: If another program changes the part after Vivarium reads it to mark it and before the mark is written, the mark is not written, nothing is overwritten, and the part does not show as published

    @brief:mark-published @id:publish-15
    Scenario: Another program changes part 2 while its mark is being written
      Given the author has typed nothing in part 2 since opening the space, and the publish dialog of part 2 is open
      And another program is set to add the line "La marea ya cubría el muelle." at the end of "part-2.md" once Vivarium has read the file to mark it and before it writes the mark
      When the author presses "Marcar como publicada" in the publish dialog
      Then "part-2.md" is byte for byte as the other program left it, ending with the line "La marea ya cubría el muelle." and with no "x-vivarium-published" line
      And every other file of the space is as it was
      And the editor shows "La marea ya cubría el muelle." and the navigator does not show part 2 marked "publicada"
      And the title bar still offers "Marcar como publicada"

  @assumed
  Rule: The publish dialog's "Copiar el texto para publicar" copies the part as the one in "Más acciones del ciclo" does, and leaves the dialog open

    @brief:mark-published @id:publish-6
    Scenario: Copying from the publish dialog
      Given today is 9 December 2026 and the publish dialog of part 2 is open
      When the author presses "Copiar el texto para publicar" in the publish dialog
      Then the clipboard holds the prose of part 2 as HTML and as plain text, with no line of its front matter, and a notice says "Parte (II) copiada · unos 2 min de lectura"
      And the decision log holds one new Copy entry for part 2 dated 2026-12-09, as the copy in "Más acciones del ciclo" writes it
      And the publish dialog is still open, and every file outside ".vivarium/" is byte for byte as it was
