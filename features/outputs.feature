Feature: An HTML file for Wattpad and a PDF for the phone, from the same text

  # Piece 12 of the plan of 2026-12-12. The orchestrator choices below are marked @assumed and cite the owner decision of
  # 2026-12-12: "build all phases tonight".

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And part 2 of chapter 5 is a draft
    And the space is a git repository with no uncommitted changes

  @assumed
  Rule: Both files come from the saved text of the part, without its title, its scene markers or its notes (owner decision of 2026-12-12)

    @brief:outputs @id:outputs-1
    Scenario: The HTML holds the prose and none of what is not the author's text to publish
      Given part 2 starts with the heading "# Parte II", holds a scene marker "<!-- scene: 7f3a -->" under a scene break, a note "<!-- nota: revisar -->" and a block quote "> Nota: cambiar el nombre"
      When the author saves the outputs of part 2
      Then the HTML file holds the paragraphs of part 2 as paragraphs, with the bold and italic of the text, and the scene break as a rule
      And it holds no heading, no "scene", no "nota" and no front matter line

    @brief:outputs @id:outputs-2
    Scenario: The PDF is the same text for reading on the phone
      Given part 2 as in the previous scenario
      When the author saves the outputs of part 2
      Then the PDF file is a valid document of phone-shaped pages that shows the same paragraphs and none of the title, the markers or the notes
      And saving again gives the same bytes

  @assumed
  Rule: The files go to a folder the author chose, never inside the prose, and through the store (owner decision of 2026-12-12)

    @brief:outputs @id:outputs-3
    Scenario: The first time Vivarium asks for the folder and keeps the choice
      Given the author has chosen no outputs folder for "Tidewater"
      When the author presses "Guardar HTML y PDF…" in the publish dialog
      Then the system's folder panel opens, and once she picks a folder both files are written there with names made from where the part lives
      And a notice says where they were saved, and the space's settings keep the folder for the next time

    @brief:outputs @id:outputs-4
    Scenario: A folder inside the work is refused
      Given the author picks a folder inside "tidewater/"
      Then nothing is written, the settings keep no folder and the notice says "Elige una carpeta fuera de tu texto."

    @brief:outputs @id:outputs-5
    Scenario: Saving the outputs changes nothing of the author's files
      When the author saves the outputs of part 2
      Then every file of the space is byte for byte as it was, except the decision log, which holds one "outputs" entry for part 2 that names both files

    @brief:outputs @id:outputs-6
    Scenario: Another run replaces the files an earlier run left
      Given the outputs of part 2 were saved once
      When the author saves them again
      Then the two files are replaced and no other file appears in the folder

  @assumed
  Rule: The outputs are offered from the publish dialog and from the branch menu (owner decision of 2026-12-12)

    @brief:outputs @id:outputs-7
    Scenario: The branch menu offers «Preparar HTML y PDF…» for a part, published or not
      When the author opens the menu of part 1, which is published
      Then it offers "Preparar HTML y PDF…" and choosing it opens a dialog that names the chosen folder and offers "Elegir carpeta…" and "Guardar HTML y PDF…"
