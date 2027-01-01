Feature: Two more kits, «Poemario» and «Texto breve», so the author's poems and stories come in

  Owner decision 2026-12-12. Vivarium is for any kind of document, and what each kind needs comes from its kit as
  data. «Narrativa larga» is no longer the only kit: «Poemario» (poems, series and collections) and «Texto breve»
  (stories, letters and poetic prose) join it. What a kind of writing has no use for (a plan, a timeline, eves, scene
  kinds) is left out of its kit and read as empty, never as an error. A poem is verse: a single line break inside a
  paragraph is a line of the poem, a blank line is a break between stanzas, and every byte stays as it was written.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the fixture "fixtures/space-additions/orillas" added as the work "Orillas" of the kit «Poemario»
    And the fixture "fixtures/space-additions/cuentos-de-casa" added as the work "Cuentos de casa" of the kit «Texto breve»

  @assumed
  Rule: The new-work screen offers every kit with its name and description, and the forms of the one she picks

    @id:kits-poetry-and-short-prose-1
    Scenario: The kit picker lists the three kits
      When the author starts a new tree
      Then «Narrativa larga», «Poemario» and «Texto breve» are offered, each with its description, and «Escritura técnica» is shown as still to come
      And «Narrativa larga» is the one chosen, with its forms «Novela por capítulos» and «Serie por entregas»
      And choosing «Poemario» offers «Colección de poemas» and «Un poema», and choosing «Texto breve» offers «Un texto» and «Colección de textos»

    @id:kits-poetry-and-short-prose-2
    Scenario: A tree of the Poemario is created with its own kit and no outline
      When she names a tree, chooses «Poemario» and the form «Un poema», and creates it
      Then its "index.md" names the kit "poetry" and the form "poem"
      And the work has no outline, because the kit has no plan to outline
      And its library card names the kit «Poemario»

  @assumed
  Rule: The Poemario has collections, series and poems, and a poem is verse that is published and holds no scenes

    @id:kits-poetry-and-short-prose-3
    Scenario: A poem opens as stanzas of lines, with its indentation, and saving without an edit changes no byte
      Given a poem whose stanzas end their lines with two spaces, one of whose lines is indented, one of whose lines opens with an em dash and one of whose stanzas is a single word
      When she opens the poem and the file is saved with no edit
      Then each stanza is one paragraph that shows each source line on its own line, with the indentation kept and without the two spaces that end a line
      And the poem's file is byte-identical, with git clean

    @id:kits-poetry-and-short-prose-4
    Scenario: Enter adds a line to the stanza, and a blank line or a second Enter begins the next stanza
      Given she is writing at the end of a stanza of a poem
      When she presses Enter and types a line, presses Enter twice and types another, and presses Shift+Enter and types a third
      Then the first line is written as a single newline inside the stanza, never as two spaces or a backslash
      And the second and the third begin stanzas, each parted from the one before by a blank line
      And reopening the poem shows the same stanzas and lines

    @id:kits-poetry-and-short-prose-5
    Scenario: One edited line changes only that line
      When she changes a word in one line of a stanza
      Then only that line differs in the file, and the other lines keep the two spaces that end them

    @id:kits-poetry-and-short-prose-6
    Scenario: What a paragraph can do, a stanza can do
      When she marks a word in a stanza as bold, comments on a line, and names a root of the work in a line
      Then the mark is written as one pair of asterisks around that word, the comment is anchored to its quote, the mention is found and the norm check reports nothing for the two spaces or the indentation

  @assumed
  Rule: The Texto breve has sections and texts that hold scenes, and the roots and lenses of a short text

    @id:kits-poetry-and-short-prose-7
    Scenario: A short text opens with its scenes, its roots and its lenses
      When she opens the work "Cuentos de casa" and its text «La llave»
      Then the text shows two scenes, the roots «Personaje», «Lugar», «Objeto» and «Relación» are offered, and the review offers «Oficio», «Voz», «Continuidad» and «Corrección»
      And the work's library card names the kit «Texto breve»

  @assumed
  Rule: What a kit has nothing for hides or explains itself calmly, and says no word of a story the kit does not tell

    @id:kits-poetry-and-short-prose-8
    Scenario: A poem has no timeline, no plan and no consistency pass
      When she opens the work "Orillas" and its poem
      Then its head does not ask who tells it
      And the title bar offers no «Cronología», the navigator's menu and the chat suggest no outline, and «Preparar» says nothing about a plan
      And «Comprobar» runs the norm and the copy-editing pass and never starts a consistency pass
      And the notebook has «Decisiones» and «Revisiones» and no «Quién sabe qué»

    @id:kits-poetry-and-short-prose-9
    Scenario: An empty poem work says what a branch of it can be in the words of its kit
      Given a work of the Poemario with no branch
      When she opens it
      Then it says that a branch is a piece of text, "una colección, una serie, un poema", and offers no outline

  @assumed
  Rule: The author's voice and practice belong to the author's space: a work of any kit reads them from there

    @id:kits-poetry-and-short-prose-10
    Scenario: The voice of each kind of writing, and one practice guide
      Given the space has a work of each of the Poemario and the Texto breve
      When she opens her voice
      Then it shows a voice for «Ficción por entregas», for «Poesía» and for «Texto breve», each kept under "voice/" in her space by the kit's voice id
      And a passage she marks in a poem goes to the voice of «Poesía»
      And her practice guide is the one file of the space that every kit reads
