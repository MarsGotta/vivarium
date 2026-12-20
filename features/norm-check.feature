Feature: Checking a part against the Spanish norm

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And part 2 of chapter 5 is a draft of 410 words that holds two dialogue lines opening with "-" instead of "—", each its own paragraph between blank lines, one pair of straight quotes "\"el Faro\"", and the sentence "Cuando la campana dio las diez, Iris se volvió: sabía lo que anunciaba."
    And the space is a git repository with no uncommitted changes

  @assumed
  Rule: Version 1 checks the prose of every work against the Spanish norm, with no setting per work, and without AI warns about four slips outside the front matter: a dialogue line opening with "-" or "--", with or without a space after it, instead of "—"; straight double quotes instead of «»; three dots instead of "…"; and two or more spaces between two words. A line made only of hyphens, the spaces that open a line and the spaces that end a line before a line break are not slips. A Markdown list item is not a slip either: a line opening with "- " counts as one when the line right before it or right after it also opens with "- ", with no blank line between them

    @brief:norm-check @id:norm-1
    Scenario: The check finds the three norm slips
      Given no AI is connected
      When the author presses "Comprobar" with part 2 open
      Then the check panel says "Norma: 2 guiones en vez de raya, 1 comillas rectas"
      And each slip is marked in the text
      And every file of the author space, the decision log included, is byte for byte as it was before the check

    @brief:norm-check @id:norm-2
    Scenario: The norm check works without any AI
      Given no AI is connected
      When the author presses "Comprobar" with part 2 open
      Then the check panel says "Norma: 2 guiones en vez de raya, 1 comillas rectas"
      And no agent process was started

    @brief:norm-check @id:norm-10
    Scenario: The norm result does not depend on an AI
      Given Claude Code is installed on the Mac and signed in, and it answers nothing
      When the author presses "Comprobar" with part 2 open
      Then the check panel says "Norma: 2 guiones en vez de raya, 1 comillas rectas", the same count and marks as with no AI connected

    @brief:norm-check @id:norm-3
    Scenario: The check finds "--" and "- " dialogue, three dots and a doubled space, and leaves a list and the rest of the Markdown alone
      Given a part whose front matter holds the line "title: \"La marea\"" and whose prose holds the dialogue lines "--No lo sé..." and "- ¿Vienes?", each its own paragraph between blank lines, a list made of the line "- sal" followed, with no blank line between, by the line "- velas", the sentence "La campana  sonó." with two spaces between "campana" and "sonó", the words "*nunca*" and "**Vance**", a line "---" between two scenes, and a line that ends in two spaces before a line break
      When the author presses "Comprobar" with that part open
      Then the check panel says "Norma: 2 guiones en vez de raya, 1 puntos suspensivos, 1 espacio doble"
      And those four slips are marked in the text and nothing else is, neither "- sal" nor "- velas"

  @property
  Rule: Text that already follows the norm raises no warning

    @brief:norm-check @id:norm-4
    Scenario: Correct dialogue, incisos, compound words and «» quotes pass clean
      Given a part whose dialogue opens with "—", with incisos such as "—dijo Nora—", compound words such as "franco-alemán", quotes in «» and "…"
      When the author presses "Comprobar" with that part open
      Then the check panel's norm row says «Norma» with «en orden» (PropComprobar, T28 of the third design review)

  Rule: Fixing the norm slips is one change the author can undo

    @brief:norm-check @id:norm-5
    Scenario: Fixing all three in one go
      Given the check of part 2 found its three norm slips
      When the author presses "Arreglar los 3" in the check panel
      Then the two dialogue lines open with "—", the quotes read «el Faro», and no other byte of "part-2.md" has changed
      And the check panel's norm row says «Norma» with «en orden» (PropComprobar, T28 of the third design review)

    @brief:norm-check @id:norm-6
    Scenario: Undoing the fix brings back every byte
      Given the author has pressed "Arreglar los 3"
      When the author presses Command-Z once and stops for 2 seconds
      Then as soon as Command-Z is pressed, the editor shows the two dialogue lines opening with "-" and the straight quotes "\"el Faro\"" again, with no slip marked
      And at that same moment the check panel says "La parte ha cambiado desde la comprobación. Vuelve a comprobarla." and offers no "Arreglar"
      And after the 2 seconds "part-2.md" is byte for byte as it was before the fix

  @assumed @property
  Rule: The fix changes only the slips: a "-" or "--" and the spaces after it become one "—" joined to the first word, a pair of straight double quotes becomes «», three dots become "…", two or more spaces between words become one, and every other byte keeps its value

    @brief:norm-check @id:norm-7
    Scenario: Fixing "--", "- ", three dots and a doubled space keeps the Markdown
      Given the part of norm-3 is open and its check found the four slips
      When the author presses "Arreglar los 4" in the check panel
      Then its dialogue lines read "—No lo sé…" and "—¿Vienes?" and the sentence reads "La campana sonó."
      And its front matter, the lines "- sal" and "- velas", "*nunca*", "**Vance**", the line "---", the two spaces before the line break and every other byte of the file are as they were
      And the check panel's norm row says «Norma» with «en orden» (PropComprobar, T28 of the third design review)

  @assumed
  Rule: "Uno a uno" goes through the marked slips one at a time, and "Arreglar esta" fixes only the one the author is on (the backlog row docs-one-by-one; PropComprobar draws «Arreglar los 3» and «Uno a uno»)

    @brief:norm-check @id:norm-14
    Scenario: One slip at a time, and only that one is fixed
      Given the check of part 2 found its three norm slips
      When the author presses "Uno a uno" in the check panel
      Then the panel says "Aviso 1 de 3" and the first slip is marked apart from the others and in view
      When the author presses "Siguiente" and then "Arreglar esta"
      Then only the second slip of the check, in the order of the text, the straight quotes of "el Faro", becomes «el Faro» in "part-2.md" and every other byte is as it was
      And the panel says "Norma: 2 guiones en vez de raya" and "Aviso 2 de 2", with the next slip marked
      And pressing "Listo" brings back "Arreglar los 2" and "Uno a uno"

  @assumed
  Rule: Comprobar writes nothing of its own: it first saves any typing not yet saved, as a pause would, and then checks the part as saved

    @brief:norm-check @id:norm-11
    Scenario: Typing not yet saved is saved, then checked
      Given part 2 is open and the author typed the words "Y luego..." at the end of its last paragraph less than 2 seconds ago, so they are not saved yet
      When the author presses "Comprobar" before those 2 seconds are up
      Then the check panel says "Norma: 2 guiones en vez de raya, 1 comillas rectas, 1 puntos suspensivos" and the three dots of "Y luego..." are marked
      And by the time the panel says so, "part-2.md" holds the words "Y luego..."

  @assumed
  Rule: A fix applies only to the text its check read: once the part changes after the check, by typing, by undoing or in another program, the fix writes nothing and the panel asks for a new check instead of offering it, and opening another part closes the panel

    @brief:norm-check @id:norm-8
    Scenario: Part 2 changed on disk after the check, so the fix writes nothing
      Given the check of part 2 found its three norm slips
      And another program then added the line "Nota al margen." at the end of "part-2.md"
      When the author presses "Arreglar los 3" in the check panel
      Then "part-2.md" holds exactly the bytes the other program left
      And the check panel says "La parte ha cambiado desde la comprobación. Vuelve a comprobarla." and no longer offers "Arreglar los 3"

    @brief:norm-check @id:norm-12
    Scenario: Typing after the check takes the old fix away
      Given the check of part 2 found its three norm slips
      When the author types the word "Sí" at the end of the last paragraph of part 2
      Then the check panel says "La parte ha cambiado desde la comprobación. Vuelve a comprobarla." and no longer offers "Arreglar los 3"
      And no slip is marked in the text, and the editor shows "Sí" with the three slips as they were

    @brief:norm-check @id:norm-13
    Scenario: Opening another part closes the check of part 2
      Given the check of part 2 found its three norm slips
      When the author opens part 1 of chapter 5
      Then the check panel is closed and no text of part 1 is marked
      And every file of the author space is byte for byte as it was before part 1 opened

  @assumed
  Rule: The check panel and the title bar's "Comprobar" match the design canvas, and the panel shows only what this change makes work

    @brief:norm-check @id:norm-9
    Scenario: The check panel looks as drawn, in light and dark
      Given no AI is connected and the window is 1440 by 900 points
      When the author presses "Comprobar" with part 2 open
      Then the check panel and the title bar's "Comprobar" match "design/canvas/Comprobar.dc.html" in light and "design/canvas/OscuroComprobar.dc.html" in dark in layout, spacing, sizes, type, colors, icons and copy, with the panel's heading "Comprobar antes de publicar", its first step "Sin IA" marked "hecho", and in it "Norma: 2 guiones en vez de raya, 1 comillas rectas" with "Arreglar los 3"
      And the check panel shows none of the spelling line, the names that look like roots, the "Oficio de esta parte" card, the "Consistencia" and "Corrección" steps, or, at its end, the counts, "Nada bloquea: tú decides cuándo está lista." and "Marcar como publicada…", because later changes bring them

  Rule: The norm reads the words of headings, list items, quotes and table cells where the editor shows them (the backlog row marks-in-rich-blocks)

    @brief:norm-check @id:norm-15
    Scenario: A slip inside a heading, a list item, a quote or a table cell is marked and fixed in place
      Given a part with a heading "El faro...", a list item "Iris dijo  hola", a quote "-Nora sube..." and a table cell "el  faro"
      When the author presses "Comprobar"
      Then each of those words is underlined in the text where it is written, and no Markdown marker is underlined
      When the author presses "Arreglar"
      Then only those words change, the heading, the list, the quote and the table keep their markers and layout, and one Command-Z brings back the text before the fix
