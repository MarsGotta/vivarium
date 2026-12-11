Feature: Bringing in the author's existing folder

  Background:
    Given the author space "fixtures/legacy-tidewater-space", a git repository whose author identity is set, with no uncommitted changes
    And its folder "tidewater/" holds the author's current files: "bible/" with three character profiles, "09-relationships.md", "11-secrets.md" and "13-chronology.docx"; "manuscript/" with the episodes "ep2-concierto-de-invierno" and "ep3-fiesta-de-la-cosecha", three parts in two chapters; "tone.md"; "skills/oficio-narrativo/"; and "notes-loose.md"
    And the space holds the folders "redes/" and "marca/", which are not the tree
    And Claude Code is installed and reports, when asked, that it is signed in
    And the agent's migration proposes the relationships "Nora e Iris" and "Theo y Nora, después" and the secret "Las cartas", the second relationship taken from a fact the bible marks as a draft of "part 2"

  Rule: Step 1 lists what is in the folder without any AI, and writes nothing

    @brief:bring-in-manuscript @id:bring-1
    Scenario: The inventory of the current folder
      When the author chooses "Traer un árbol existente" in the library
      Then "Traer un árbol existente" opens at its first step "Inventario", with "Esto es lo que hay" and one line each for "Biblia", "Manuscrito", "Tono y skills" and "Sin reconocer", with 5, 3, 2 and 2 files
      And the agent was not started
      And every file of the space is byte for byte as it was, and ".vivarium/" holds nothing

  Rule: Step 2 is the table of what becomes what, and nothing is touched until step 4

    @brief:bring-in-manuscript @id:bring-2
    Scenario: The plan of the conversion
      Given the author is at the inventory
      When the author presses "Ver el plan"
      Then the table "Plan de conversión" shows, from "Archivo de hoy" to "En Vivarium", "bible/04-nora-vance.md" as the root "Nora Vance" of the kind "Raíz · Personaje" made "Sin IA", "bible/09-relationships.md" as the relationships made "La IA separa" and "bible/11-secrets.md" as the secrets made "La IA extrae"
      And it shows "manuscript/ep3-fiesta-de-la-cosecha/cap-05-iris/" as the branches "Capítulo 5 · 2 partes" made "Sin IA", "tone.md" as the "Tono" made "Sin IA", "skills/oficio-narrativo/" as the author's skill and "notes-loose.md" as "Sin reconocer", "Se archiva tal cual" and "Revisar a mano"
      And the page says that the originals are archived and linked to their replacement
      And every file of the space is byte for byte as it was

  Rule: Step 3 is the agent's proposal by groups, made through Vivarium's tools, and the author accepts, corrects or discards each group; nothing but Vivarium's own record of the proposals is written

    @brief:bring-in-manuscript @id:bring-3
    Scenario: The author decides each group of the proposal
      Given the author is at the plan
      When the author presses "Pedir la propuesta a la IA"
      Then the agent runs once, with only Vivarium's tools, and the page shows the groups "Personajes", "Relaciones", "Secretos" and "Ramas" with "Aplicar la migración" disabled
      And "Relaciones" shows "Nora e Iris" and "Theo y Nora, después" with what the bible says of each, and the draft one is marked "borrador"
      When the author corrects the name "Nora e Iris" to "Nora y Iris", accepts the groups "Personajes", "Relaciones" and "Ramas" with "Aceptar el grupo", and discards the group "Secretos" with "Descartar el grupo"
      Then "Aplicar la migración" is enabled, with "4 de 4 grupos revisados"
      And every file of the space outside ".vivarium/" is byte for byte as it was

  Rule: Step 4 saves a named version of everything, converts through the store, archives the originals and links them to their replacement, and leaves what is not the tree alone

    @brief:bring-in-manuscript @id:bring-4
    Scenario: Applying the migration to "Tidewater"
      Given the author accepted every group of the proposal, "Secretos" among them
      When the author presses "Aplicar la migración"
      Then the space's git history holds a named version "Antes de traer «Tidewater»" whose files are exactly the folder as it was
      And each profile, relationship and secret of the bible is a root of its type under "roots/", and each episode, chapter and part is a branch under "branches/", with the work's "index.md" and "tone.md"
      And every original is under "archive/" with the bytes it had, the replacement of each links to it, and "archive/index.md" lists each original with its replacement
      And "notes-loose.md" and "bible/13-chronology.docx" are archived as they were
      And "redes/" and "marca/" are byte for byte as they were
      And the author's skills are copied into the space-level "skills/" folder the spec gives them, where no existing file is ever overwritten: a skill whose name is already taken stops the migration as a conflict before anything is converted
      And a file inside "Tidewater" that git ignores or that cannot be read is left where it was, unmoved, and the final report lists it as left as it was
      And the work opens in the library as "Tidewater" with its three parts

  Rule: An interrupted migration offers to resume where it stopped or to go back to the version from before, and no byte of an original is lost either way

    @brief:bring-in-manuscript @id:bring-5
    Scenario: A migration cut off halfway is resumed
      Given the author accepted every group and Vivarium was stopped while applying, with part of the files converted
      When the author opens the space again
      Then the library offers "La migración se detuvo" with "Retomar donde se quedó" and "Deshacer la migración"
      When the author presses "Retomar donde se quedó"
      Then the migration ends as if it had not been cut, with the same files as in bring-4, and the final report opens
      And every archived file has exactly the bytes its original had

    @brief:bring-in-manuscript @id:bring-6
    Scenario: A migration cut off halfway is undone
      Given the author accepted every group and Vivarium was stopped while applying, with part of the files converted
      When the author opens the space again and presses "Deshacer la migración"
      Then every file of the space is byte for byte as it was before the migration, and no file of it is missing or new

  Rule: A fact the bible marks as a draft stays a draft in its root, tied to the part it comes from, and the final report says what was migrated, what stayed as drafts and what needs review by hand

    @brief:bring-in-manuscript @id:bring-7
    Scenario: The draft fact and the final report
      Given the author accepted every group of the proposal
      When the migration ends
      Then "roots/relationships/theo-y-nora-despues.md" has the status "draft" and a source that is the converted "part-2.md" of chapter 5, while "roots/relationships/nora-e-iris.md" has the status "stable"
      And the final report says "«Tidewater» ya está en Vivarium" with "6 raíces" (the 3 of characters and the 3 the proposal made), "7 ramas", "1 hechos en borrador" and "2 a revisar a mano", the last two being "notes-loose.md" and "bible/13-chronology.docx", archived

  Rule: The screens match their artboards, light and dark, and show only what works

    @brief:bring-in-manuscript @id:bring-8
    Scenario: Each step and state as drawn
      Given the artboards "TraerObra", "TraerObraPropuesta" and "EstadosMigracion" and their dark twins
      When the author goes through the inventory, the plan, the proposal, the applying, the interrupted state and the final report
      Then the page, the steps, the table, the group list, the cards, the footer and the states have the boxes and computed styles of the drawing, in light and in dark
      And nothing drawn for a feature that does not work yet is shown
