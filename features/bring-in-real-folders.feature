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

  Rule: A file that had a front matter of its own brings in one front matter, never a second one in the text

    @brief:bring-in-real-folders @id:real-16 @assumed
    Scenario: The front matter of a source file is folded into Vivarium's and never shown as prose
      Given the outline, the tone and the Zeed of the folder start with a front matter of their own, such as "type: Escaleta" and "title: "Escaleta"", and the voice skill holds a second front matter after its first
      When the migration ends
      Then each document made of them has one front matter, with Vivarium's "type" and keys first
      And the source's other keys follow in their order and with their bytes, and a source "title" stands when Vivarium sets none
      And no front matter shows in the text of the document, of the voice or of the practice guide
      And the original stays in the archive with its bytes

  # The whole author space, not only the novel (2026-12-13). The labelling guide the product owner wrote for the
  # author's own agent is the contract; the choices below that it does not say are marked @assumed.

  @assumed
  Rule: The plan shows every work the space holds, with its kit and its name, and the name of the space, before anything is written

    @brief:bring-in-real-folders @id:real-17
    Scenario: Each folder of «obras/» is a work, and the plan shows which kit and which name it gets
      Given the prepared author space "fixtures/labelled-space" holds a novel in the author's own format, the folders "obras/poemas/", "obras/cuentos/" and "obras/prosa-poetica/", and a loose text labelled as a work
      When the author opens "Traer un árbol existente"
      Then the plan lists the novel, "Poemas" as «Poemario» by the name of its folder, "Cuentos del puerto" as «Texto breve» by its own label, "Prosa poetica" as «Texto breve» by the name of its folder and the loose text as a work of one text
      And the plan says «Noria» for the space, from the label in the space's own marker, or else from its folder's name made readable and never from "AGENTS.md", and nothing in the folder was written

    @brief:bring-in-real-folders @id:real-18
    Scenario: A folder no label and no word of a kit names is asked for its kit
      Given "obras/varios/" has no «tipo_de_obra» and its name is none of the words of a kit
      When the author opens the plan
      Then that work asks for its kit and the confirm button stays disabled until the author chooses one

    @brief:bring-in-real-folders @id:real-19
    Scenario: Two files that may be the same text are listed for the author to decide
      Given "obras/Te vi aparecer.md" and "obras/prosa-poetica/te-vi-aparecer.md" have the same text, and then different text
      When the author opens the plan
      Then the pair is listed with whether the text is the same, and the loose one is left out by default only when it is
      And a pair of different texts brought in together waits for a decision

    @brief:bring-in-real-folders @id:real-20
    Scenario: Confirming the plan names the space, converts each folder of texts and leaves what is not hers to touch
      Given the author confirms the plan
      When the conversions end
      Then "vivarium.yml" holds the name of the space, each folder of texts is a work of its kit whose texts are branches with their own bytes and whose originals are archived, and each can be undone
      And "marca/", "redes/", "output/", "AGENTS.md", "escritura/", "origen.md" and "obras/README.md" are byte for byte as they were

  @assumed
  Rule: A label the author writes says what a file or a section is, and wins over what the names suggest

    @brief:bring-in-real-folders @id:real-21
    Scenario: «vivarium.tipo» in a file's front matter says what the file is
      Given files of the bible labelled «relación» with «entre», «secreto» with «lo_saben» and «no_lo_saben», «lugar» with «alias» and «ignorar»
      When the migration ends
      Then the relationship is between the two characters it names, the secret says who knows it and who does not, the place answers to its aliases and the ignored file makes no root and stays where it was

    @brief:bring-in-real-folders @id:real-22
    Scenario: A comment under a heading marks its section: characters, a relationship, a reference or nothing
      Given the sections of a cast file carry «personajes», «relación entre=…», «referencia» and «ignorar»
      When the migration ends
      Then each row of the marked table is a character with its columns as fields, the pair is a relationship, the reference stays one and the ignored section makes no root

    @brief:bring-in-real-folders @id:real-23
    Scenario: Without a label, a pair of known characters is a relationship, and a table is not a list of characters
      Given a section and a file named «A y B» whose two names are characters the folder knows, and a table of people with no marker
      When the migration ends
      Then the pair is a relationship between them and its file is that relationship's body, and the table makes no character of each row

    @brief:bring-in-real-folders @id:real-24
    Scenario: The words of the plan's state column and its dates give each part its state
      Given the plan says «Publicada» with a day, «Programada» with a day, «Aprobada» and «Borrador» for parts of a chapter
      When the migration ends
      Then the parts are published with that day, scheduled for that day, approved and draft, and a scheduled part with no day is only approved

    @brief:bring-in-real-folders @id:real-25
    Scenario: A comment under a chapter heading says who tells it, and «nota» comments leave the prose
      Given a chapter heading is followed by «<!-- vivarium: punto de vista = X -->» and a paragraph by «<!-- nota: … -->»
      When the migration ends
      Then the chapter's point of view is the root of X, and the note is in «notes.md» and not in the prose

    @brief:bring-in-real-folders @id:real-26
    Scenario: An entry of the retired list says what it is and who it is about
      Given an entry of the list says «tipo: saber», «quien» and «hasta»
      When the migration ends
      Then it is an entry of «Quién sabe qué» that says who it is about and until when, and its phrases are still looked for

  @assumed
  Rule: The author's guides of the craft are read by the chat where they are

    @brief:bring-in-real-folders @id:real-27
    Scenario: The files of «escritura/» and «origen.md» are listed with the skills and read whole, and nothing else of the space is
      Given the space holds "escritura/guia-narrativa.md", "origen.md", "AGENTS.md" and "marca/guia.md"
      When the chat lists the skills and reads each of those files by name
      Then it gets the two guides, and «AGENTS.md» and «marca/guia.md» are refused
      And Ajustes shows each guide among the skills with the same modes, and no file moved

    @brief:bring-in-real-folders @id:real-28
    Scenario: «arco», «grupo» and «motivo» are the types the kit declares, and a reference when it declares none
      # Corrected by the author's decision of 20 December 2026: the narrative kit gains Grupo and Motivo.
      Given files of the bible labelled «arco», «grupo» and «motivo» in a work of the narrative kit
      When the migration ends
      Then the «arco» is an Arc root, the «grupo» is a Group root and the «motivo» is a Motif root, each with its text untouched
      And a kit that declares no such type brings the label in as a reference, and the proposal says that this kind of work has no such type

    @brief:bring-in-real-folders @id:real-29
    Scenario: «no_lo_saben» is the root's unknown-by field, which the knowledge ledger and the scene checks read
      Given a secret labelled with «lo_saben» and «no_lo_saben»
      When the migration ends
      Then the secret's known-by and unknown-by fields name those characters' roots

    @brief:bring-in-real-folders @id:real-30
    Scenario: A second analysis table inside a character's text stays in the text and fills no field of the root
      # The author's decision of 20 December 2026: one source for each fact.
      Given a character's profile with a «Ficha» data table and, further down, a table headed «Clave» and «En Lena»
      When the migration ends
      Then the «Ficha» rows fill the root's fields and the «Ficha» heading goes with its table
      And the analysis table stays in the root's text byte for byte, and none of its rows («Lo que quiere») fills a field
