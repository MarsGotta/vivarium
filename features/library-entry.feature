Feature: The library asks before keeping versions, says each tree's next planned delivery and opens the practice guide
  The product owner decided on 2026-12-11 that everything the design canvas draws belongs to the first version.
  The library (Biblioteca, EstadosBiblioteca) offers what the author space needs and never pushes: a question about
  versions that can wait, the next planned date of a tree on its card with no notice and no countdown, and the
  author's practice guide.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the author space is not a git repository, so it keeps no versions

  Rule: A space that keeps no versions asks permission once, in the library, before creating a repository (E07)

    @brief:library-entry @id:library-1
    Scenario: «Permitir» starts the versions inside the folder and nothing else
      Given the author opens the library of the space
      Then the library shows "Guardar versiones en" followed by the folder's name, with the line "Esta carpeta aún no guarda versiones. Vivarium creará un repositorio git dentro para poder volver atrás. No sube nada a internet." and the buttons «Permitir» and «Ahora no», as EstadosBiblioteca.dc.html draws them
      And no repository exists yet and no file of the space changed
      When the author presses «Permitir»
      Then the folder holds a git repository at its root and the card is gone
      And no file the author wrote changed

    @brief:library-entry @id:library-2
    Scenario: «Ahora no» is kept in the space's settings and nothing asks again
      Given the author opens the library of the space
      When the author presses «Ahora no»
      Then the card is gone and the folder holds no repository
      And ".vivarium/space.json" holds the key "versions" with the value "declined"
      When the app is opened again on the same space
      Then the library does not ask about versions again

    @brief:library-entry @id:library-3
    Scenario: Saying no in the first-run wizard is not asked again in the library
      Given the author chose an existing folder in the first-run wizard and unchecked the keeping of versions
      When the library opens
      Then the library does not ask about versions and the folder was not written to

    @brief:library-entry @id:library-4
    Scenario: A repository that cannot be made says so and changes nothing
      Given the author space lies inside another git repository
      When the author presses «Permitir»
      Then the card says "No se ha podido empezar a guardar versiones. No se ha tocado nada de tu carpeta." and offers the buttons again
      And no file of the space changed and no repository was made inside it

  # 13 December decision, PropBiblioteca: the library has no list of deliveries. The card of the tree says its next planned
  # date, and every planned date of a work lives in Cuaderno › Entregas.
  @assumed
  Rule: The card of a tree says its next planned delivery and treats a date that has passed like any other (E57)

    @brief:library-entry @id:library-5
    Scenario: The next planned date on the tree's card, with no notice
      Given part 2 of chapter 5 of "Tidewater" is planned for 2031-12-12 and part 3 is planned for 2025-12-05 and not published
      When the author opens the library
      Then the card of "Tidewater" says "Próxima entrega prevista: vie 5 dic", the earlier of the two, as PropBiblioteca draws it
      When part 3 is planned for 2031-12-05 instead
      Then the card says "Próxima entrega prevista: vie 5 dic" with the same color and type as the date that had passed
      And the library shows no «Próximas entregas», no «retraso», no countdown and no counter

    @brief:library-entry @id:library-6
    Scenario: A tree with no planned date says none
      Given no branch of any tree has a planned date
      When the author opens the library
      Then the card of "Tidewater" has no «Próxima entrega prevista» line and the library has no «Próximas entregas»

  Rule: The practice guide opens from the library, and the library says what the author practises now

    @brief:library-entry @id:library-7
    Scenario: The header button and the «Lo tuyo» row open the guide
      Given the space holds "practice/narrative-guide.md" with a heading «Ahora» whose first paragraph is "subtexto en el diálogo"
      When the author opens the library
      Then the title bar has the button «Guía de práctica» and «Lo tuyo, en todos tus árboles» has the row «Guía de práctica» with the secondary line "Ahora: subtexto en el diálogo", as Biblioteca.dc.html draws them
      When the author presses the row
      Then Vivarium shows the guide on its own screen, and no file of the space changes

    @brief:library-entry @id:library-8
    Scenario: With no guide the library offers none
      Given the space holds no practice guide
      When the author opens the library
      Then neither the button «Guía de práctica» nor its row is shown

    @brief:library-entry @id:library-9
    Scenario: Every drawn state matches its artboard in light and dark
      Given the artboards "Biblioteca", "BibliotecaVacia" and "EstadosBiblioteca" and their dark twins
      When the author opens the library with a planned date and a practice guide, and with the question about versions
      Then the title bar, the question, the card's «Próxima entrega prevista» line and the «Lo tuyo» list have the boxes and computed styles of the drawing
