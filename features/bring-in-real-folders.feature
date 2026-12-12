Feature: Bringing in a folder as a real author keeps it
  A trial on a copy of a real author's folder showed that bringing in a folder shaped like theirs would stop halfway
  and would make a mess of what it did convert: an episode in one file became one "part", every numbered file of the
  bible a character and every generated note a file in the archive. The fixture "legacy-serial-space" has the same
  shapes with invented text only: one file per episode with its headings and editorial notes, a guide with a status
  table, numbered bible files of mixed kinds with a cast file, a generated graph of typed notes, an index of its own,
  a voice skill and a narrative guide beside the folder, and no repository and no "vivarium.yml". What the kit says
  about structure (the words of the levels, the opening word «Víspera», the sections and columns of a guide, the types
  of a graph) is data of the kit. Every original goes to "archive/" with its bytes, every decision is the author's in
  the proposal, and the version from before and the way back keep working.

  Background:
    Given the author space "fixtures/legacy-serial-space", a plain folder with no git repository and no "vivarium.yml"
    And its folder "faro/" holds "index.md" (OKF "0.3", titled "Las luces del muelle"), "tono.md", "manuscrito/" with the episodes "ep1-la-llegada.md", "ep2-la-tormenta.md" and "ep3-el-aviso.md", a guide "00-guia-y-estado.md" with a «Dónde estamos» section and a status table, and "README.md", "biblia/" with nine numbered files of mixed kinds, "grafo/" with typed notes and "transcripciones/t1/e01.html"
    And beside it "skills/voz-faro/SKILL.md" and "escritura/guia-narrativa.md"
    And Claude Code is installed and reports, when asked, that it is signed in

  Rule: A plain folder becomes an author space only when the author allows it, and then it starts keeping versions

    @brief:bring-in-real-folders @id:real-1
    Scenario: «Crear el espacio aquí» makes the marker and the first version and nothing else
      Given the author opens the folder in Vivarium
      Then Vivarium says «Esta carpeta no es un espacio de Vivarium» and offers to create "vivarium.yml" and start keeping versions
      And no file or folder was created in the folder
      When the author presses «Crear el espacio aquí»
      Then the folder holds "vivarium.yml" and a git repository whose only version holds that file
      And no file the author wrote changed, and the library offers "Traer un árbol existente"

  Rule: A folder whose index is OKF but not Vivarium's is offered, and its own index never stops the conversion

    @brief:bring-in-real-folders @id:real-2
    Scenario: The folder with an index of its own is offered and its conversion finishes
      Given the author space is a git repository with no uncommitted changes
      When the author opens "Traer un árbol existente"
      Then the inventory lists "faro/" with 15 files of the bible, 5 of the manuscript, 1 of the tone and 6 that nothing recognizes
      When the author goes through the proposal and applies the migration
      Then the conversion ends and the work's "index.md" is Vivarium's, with the kit and the form
      And the folder's own "index.md" is in the archive as "archive/legacy-index.md" with its bytes, and "archive/index.md" lists it

  Rule: A file that holds an episode is split by its headings into the episode, its eve, its chapters and its parts

    @brief:bring-in-real-folders @id:real-3
    Scenario: The headings become branches and the editor's notes are kept aside
      When the migration ends
      Then "faro/branches/ep1-la-llegada/" holds "branch.md" of level episode with the plan of the episode, "eve-marta.md", "ch-01-ines/" with "part-1.md" and "part-2.md", and "ch-02-teo/" with "part-1.md", each with its order and its title
      And a chapter with no parts is one part, and an episode with no chapter is a planned branch with its plan
      And no part holds a blockquote that opens with a bold label, and "faro/branches/ep1-la-llegada/notes.md" holds every one of them as it was written, with the place it came from
      And a quotation without a bold label stays in the prose of its part
      And no guide of the manuscript is a part

    @brief:bring-in-real-folders @id:real-4
    Scenario: The status and the day of each part come from the guide or from the author
      Given the guide's table says chapter 3 is «Publicado el 2026-11-20» and chapter 4 is «Parte I programada» and the author dated episode 1 as 2026-11-27 in the proposal
      When the migration ends
      Then every part of episode 1 is "stable" and published on 2026-11-27
      And the parts of chapter 3 are "stable" and published on 2026-11-20
      And the parts of chapter 4 are drafts and the proposal showed what the guide said of them

  Rule: The author says what each file of the bible is, and a file of several characters is split by its sections

    @brief:bring-in-real-folders @id:real-5
    Scenario: A group asks what each file is, with the kit's words as the first guess
      When the author reaches the proposal
      Then the group «Biblia» lists each numbered file with what it will be: «Una referencia» for the starting point, «La Semilla» for the season, «La Escaleta» for the outline, «Un reparto: un personaje por sección» for the cast and «Un personaje» for the two profiles
      And the author can choose another kind for any file or section, and «Archivarlo tal cual» leaves it out
      When the migration ends
      Then "zeed.md" and "outline.md" are the season and the outline, the cast made one character root for each section the author kept and the section left out is only in the archived file, and every original is archived with its bytes

  Rule: The typed notes of a generated graph become roots with aliases instead of being archived

    @brief:bring-in-real-folders @id:real-6
    Scenario: The notes of the graph are decided by their type
      When the author reaches the proposal
      Then the group «Notas del grafo» lists each type of note with how many there are and what they will be, and the author can choose another kind for a type
      When the migration ends
      Then each character note is the root of that character with the name of its file as an alias, a place note is a place root and a relationship note that links two characters is a relationship between them
      And a note that names the same person as a root already made adds its alias to that root instead of making a second one
      And the notes of the deliveries are archived as they were

  Rule: Where we are, the Zeed, the outline, the voice and the practice guide have their places

    @brief:bring-in-real-folders @id:real-7
    Scenario: The guides and skills are made documents when the author accepts them
      When the author reaches the proposal
      Then the group «Documentos» lists "where-we-are.md" from the «Dónde estamos» section, the voice made of the voice skill and the practice guide made of the narrative guide
      When the author accepts the group and the migration ends
      Then "faro/where-we-are.md" holds that section, "voice/current/narrative.md" holds the voice skill's text, and "practice/narrative-guide.md" has the heading «Ahora» with the paragraph under «Qué practicar»
      And the skill and the guide stay where they were with their bytes

  Rule: The work has the name the author gives it, and the conversion can be undone

    @brief:bring-in-real-folders @id:real-8
    Scenario: The title comes from the index, the author may change it, and going back leaves everything as it was
      Given the proposal's card «Nombre de la obra» says «Las luces del muelle», the title of the folder's index
      When the author changes it to «Las luces del muelle (primera edición)» and the migration ends
      Then the version from before is named «Antes de traer «Las luces del muelle (primera edición)»» and the work's title is that name
      When the author presses «Deshacer la migración»
      Then every file of the space is byte for byte as it was before the migration, and "voice/" and "practice/" do not exist

  Rule: Going back never deletes what the author edited or an original it could not put back, and nothing stops the conversion halfway

    @brief:bring-in-real-folders @id:real-9
    Scenario: A file edited after the bring-in stays, with the original it came from
      Given the migration ended and the author edited the work's "index.md" afterwards
      When the author presses «Deshacer la migración»
      Then the edited file stays as the author left it, "archive/legacy-index.md" still holds the original index with its bytes, and the page says which files stayed
      And a converted file is only removed when its bytes are exactly the ones the conversion wrote

    @brief:bring-in-real-folders @id:real-10
    Scenario: An archive already in the folder is never overwritten and never stops the conversion
      Given the folder already holds "archive/biblia/01-punto-de-partida.md" with other text
      When the author applies the migration
      Then the conversion ends, the file that was there is untouched, and the original is archived beside it with a number in its name
      And a folder of the conversion that is a link, or a note whose bold label is not one of the kit's, is never followed or moved out of the prose

  Rule: What a bring-in made reads right in every screen, whatever time its files have

    @brief:bring-in-real-folders @id:real-11
    Scenario: «Sigues en» is the part the author last worked on, or else the one after the last published
      Given the migration ended and its files have slightly different modification times, the last ones in the last part of the tree
      When the author opens the library
      Then the work says «Sigues en Episodio 2 · Capítulo 4 · Parte (I)», the first part that is not published after the last one that is
      And the resume offer names that same part
      And once a version of the author's own saves another part, «Sigues en» and the offer are that part
      And no modification time is read to say where the author is

    @brief:bring-in-real-folders @id:real-12 @assumed
    Scenario: An eve keeps the word the kit opens it with
      Given the manuscript had «Víspera · Marta» as an opening heading
      When the migration ends
      Then the eve's file carries "x-vivarium-label" with «Víspera · Marta»
      And the navigator, the calendar and every label of a part show «Víspera · Marta», never «Parte (0)»

    @brief:bring-in-real-folders @id:real-13
    Scenario: A published part shows its published day and offers nothing to mark
      Given a part the bring-in wrote as published, with "status: stable" and "x-vivarium-published"
      When the author opens it
      Then its header says «Publicada el» with that day, with no planned-day chip and no «Sin fecha»
      And «Comprobar» does not offer «Marcar como publicada…»

    @brief:bring-in-real-folders @id:real-14
    Scenario: The guides of a chapter and an episode are notes, and the prose stays
      Given a chapter and an episode of the manuscript open with «> **Guía.** …» blocks
      When the migration ends
      Then "notes.md" holds those blocks as they were written, and the chapter and the episode hold none of them
      And the text of the chapter and of the episode that is not a note is untouched

    @brief:bring-in-real-folders @id:real-15
    Scenario: A link of a converted root to a note that was archived still resolves
      Given a file of the bible links to a note of the graph that the migration archives, and to a file that does not exist
      When the migration ends
      Then the root links to the archived note and the project health lists no broken link for it
      And the link to the file that does not exist is left as written and stays a warning
