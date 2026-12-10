Feature: A planned delivery date, and the appearance of the app

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository with no uncommitted changes

  Rule: The planned date is written in the part's own front matter, through the store, and shown as drawn

    @brief:appearance-and-planned-date @id:look-1
    Scenario: Set a part's planned date from its header (E57)
      Given part 2 of chapter 5 is open and has no planned date
      When the author sets its planned date to Friday 12 December 2031 from the header
      Then the front matter of "part-2.md" stores "2031-12-12" as "x-vivarium-planned"
      And every other byte of "part-2.md" and every other file of the space is as it was
      And the header shows "Prevista: vie 12 dic" as Main.dc.html draws it

    @brief:appearance-and-planned-date @id:look-2
    Scenario: The library card shows the work's next planned delivery (E57)
      Given part 2 of chapter 5 has the planned date 2031-12-12
      When the author opens the library
      Then the card of "Tidewater" shows "Próxima entrega prevista: viernes 12 de diciembre" as Biblioteca.dc.html draws it

    @brief:appearance-and-planned-date @id:look-3
    Scenario: A planned date that passes looks exactly the same (E57)
      Given part 2 of chapter 5 has the planned date 2031-12-12 and is not published
      When that date has passed
      Then the date looks exactly the same on the branch and in the library
      And Vivarium shows no notice, no countdown and no color change

  Rule: The appearance is chosen in Settings and kept in the space's settings

    @brief:appearance-and-planned-date @id:look-4
    Scenario: Choose the appearance (E58)
      When the author opens Settings and chooses the dark appearance
      Then the app shows the dark appearance at once, in every window
      And the choice is kept in the space's settings, written through the store
      And Settings offers "Claro", "Oscuro" and "Como el sistema" as AjustesSecciones.dc.html draws them

    @brief:appearance-and-planned-date @id:look-5
    Scenario: With the system's appearance, the app follows macOS live (E58)
      Given the appearance is set to the system's and macOS is in the light appearance
      When macOS switches to the dark appearance
      Then the app switches to dark at once, without restarting
      And it switches back at once when macOS returns to the light appearance

    @brief:appearance-and-planned-date @id:look-6
    Scenario: Every text keeps its contrast in both appearances (E58)
      When the author looks at the library, the workspace with a part open and Settings in the light and dark appearances
      Then every text keeps a contrast of 4.5:1 or more against its background
