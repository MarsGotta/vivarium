Feature: Copying a part for publishing, and keeping a record of checks and copies

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And part 2 of chapter 5 is a draft of 410 words that holds two dialogue lines opening with "-" instead of "—", one pair of straight quotes "\"el Faro\"", and the words "*nunca*" and "**Vance**" in its prose
    And part 2 of chapter 6 is a draft of 370 words whose prose follows the norm: its dialogue opens with "—", its quotes are «», and it holds no three dots and no doubled space
    And the space is a git repository with no uncommitted changes

  @assumed
  Rule: Copying for publishing first saves what the editor holds, then puts that prose on the clipboard as HTML with italics and bold and as plain text with the same characters, changing no punctuation and leaving out the front matter; the reading time is the word count divided by 200, rounded, never less than 1 minute

    @brief:copy-for-publishing @id:copy-1
    Scenario: After the fix, the whole part is copied ready to paste
      Given the author has pressed "Arreglar los 3" in the check panel of part 2 of chapter 5
      When the author chooses "Copiar el texto para publicar" in "Más acciones del ciclo"
      Then the clipboard holds a plain-text version that is the text of chapter 5's "part-2.md" after its front matter, every paragraph in order, with "*nunca*" written "nunca", "**Vance**" written "Vance" and no other character changed
      And it holds an HTML version with one paragraph for each paragraph of that text, in the same order and with the same characters, where "nunca" is in italics and "Vance" in bold
      And in both versions the two dialogue lines open with "—" and the quotes read «el Faro»
      And neither version holds any line of the front matter
      And a notice says "Parte (II) copiada · unos 2 min de lectura"

    @brief:copy-for-publishing @id:copy-2
    Scenario: Before the fix, ⇧⌘C copies the slips as written and what was just typed
      Given the norm slips of part 2 of chapter 5 are not fixed
      And the author typed the word "Fin." at the end of the last paragraph of part 2 of chapter 5 less than 2 seconds ago
      And chapter 5's "part-2.md" does not hold "Fin." yet
      When the author presses ⇧⌘C
      Then both versions on the clipboard hold the two dialogue lines opening with "-" and the quotes "\"el Faro\"" as part 2 of chapter 5 writes them, and end with "Fin."
      And chapter 5's "part-2.md" holds the typed "Fin." and no other change

  @assumed
  Rule: Copying never saves over a change made to the part outside Vivarium; it then saves nothing, copies nothing, records nothing and says why

    @brief:copy-for-publishing @id:copy-5
    Scenario: A part changed outside Vivarium is neither saved over nor copied
      Given the clipboard holds the text "anterior"
      And the author typed the word "Fin." at the end of the last paragraph of part 2 of chapter 5, and chapter 5's "part-2.md" does not hold it yet
      And another program has added the line "Nota del margen." at the end of chapter 5's "part-2.md" after Vivarium last read it
      When the author chooses "Copiar el texto para publicar" in "Más acciones del ciclo"
      Then the clipboard still holds "anterior"
      And chapter 5's "part-2.md" holds "Nota del margen." and not "Fin."
      And the editor still shows "Fin." at the end of the last paragraph
      And a notice says "No se ha copiado: la parte ha cambiado fuera de Vivarium"
      And the decision log gains no entry

  @assumed
  Rule: Every check and every copy adds one entry at the end of the decision log, naming the part's chapter and number, even when it finds nothing, and leaves the earlier entries as they were

    @brief:copy-for-publishing @id:copy-3
    Scenario: A check that finds nothing is recorded
      Given today is 9 December 2026 and no AI is connected
      And part 2 of chapter 6 is open
      When the author presses "Comprobar"
      Then the check panel's norm row says «Norma» with «en orden» (PropComprobar, T28 of the third design review)
      And the decision log gains one entry dated 2026-12-09 that names part (II) of chapter 6, 0 norm warnings and no consistency pass

    @brief:copy-for-publishing @id:copy-6
    Scenario: A later check that finds a slip adds its own count after the earlier entry
      Given today is 9 December 2026 and no AI is connected
      And the author pressed "Comprobar" on part 2 of chapter 6 and the decision log gained its entry with 0 norm warnings
      And the author then added the sentence "Y entonces..." at the end of its last paragraph, after one space
      When the author presses "Comprobar"
      Then the check panel says "1 aviso de norma: 1 puntos suspensivos" and marks the "..."
      And the entry with 0 norm warnings is unchanged, byte for byte
      And the last line of the decision log is a new entry dated 2026-12-09 that names part (II) of chapter 6, 1 norm warning and no consistency pass

    @brief:copy-for-publishing @id:copy-4
    Scenario: A copy is recorded after the earlier entries and tells two chapters' part (II) apart
      Given today is 9 December 2026
      And the decision log holds 2 lines: a review decision dated 2026-12-08, then the entry Vivarium added when the author copied part 2 of chapter 5
      And the author has since quit Vivarium, opened "Tidewater" again and opened part 2 of chapter 6
      When the author chooses "Copiar el texto para publicar" in "Más acciones del ciclo"
      Then the first 2 lines of the decision log are unchanged, byte for byte
      And its 3rd and last line is an entry dated 2026-12-09 that says part (II) of chapter 6 was copied, naming a branch other than the one the 2nd line names
      And each of its 3 lines holds one JSON object with its date
      And a notice says "Parte (II) copiada · unos 2 min de lectura"
      And after the author quits Vivarium and opens "Tidewater" again, the decision log still holds those 3 lines byte for byte, the last one dated 2026-12-09 and naming part (II) of chapter 6

  @assumed
  Rule: When the decision log can't take a copy's entry, the part is still copied, the notice says it was not recorded and the log stays as it was; copying again records it once

    @brief:copy-for-publishing @id:copy-7
    Scenario: A copy the decision log can't take is still copied and says it was not recorded
      Given part 2 of chapter 5 is open
      And the decision log holds 2 lines and can't be written
      When the author chooses "Copiar el texto para publicar" in "Más acciones del ciclo"
      Then the clipboard holds part 2 of chapter 5 as plain text and as HTML
      And a notice says "Parte (II) copiada, pero no se ha podido anotar en el registro"
      And the decision log is unchanged, byte for byte

    @brief:copy-for-publishing @id:copy-8
    Scenario: Copying again once the log can be written records the copy once
      Given today is 9 December 2026 and part 2 of chapter 5 is open
      And a copy of it could not be recorded because the decision log, holding 2 lines, could not be written
      And the decision log can be written again
      When the author chooses "Copiar el texto para publicar" in "Más acciones del ciclo"
      Then the first 2 lines of the decision log are unchanged, byte for byte
      And it gains exactly one line, an entry dated 2026-12-09 that says part (II) of chapter 5 was copied
      And a notice says "Parte (II) copiada · unos 2 min de lectura"
