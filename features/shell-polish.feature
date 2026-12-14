Feature: The window shell keeps its buttons on the title bar's line, the side columns resize, and the practice guide explains itself
  The product owner tested the installed app on 2026-12-11 and asked for three things: the window buttons sit on the line the
  title bar draws, the workspace's navigator and panel can be dragged to the width the author wants, and the practice guide says
  what it is for.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it

  Rule: The window's close, minimise and zoom buttons are centred on the line BarraTitulo and Main draw

    @brief:shell-polish @id:shell-1
    Scenario: In the main and the Settings windows, in light and dark, the buttons' centres are on the bar's line
      Given the author opens the work, and then Settings
      Then in each window the three buttons are centred 26 points below the top of the content, the middle of the 52-point title bar where the panel toggle and the work's title are centred
      And their centres are 24, 44 and 64 points from its left edge

    @brief:shell-polish @id:shell-2
    Scenario: They stay there after the window is resized and the appearance changes
      Given the author opens the work
      When the window is resized and the appearance changes
      Then the three buttons are still centred on the bar's line

  Rule: The navigator and the panel are resized by dragging a handle on their inner edge

    @brief:shell-polish @id:shell-3
    Scenario: A handle on each inner edge drags its column, and the text column keeps its drawn measure
      Given the author opens the work, whose columns have the drawn widths, 248 and 340
      When the author drags the handle between the navigator and the editor to the right
      Then the navigator is wider, within its limits, and the editor's text column is not narrower than the 640 points drawn
      And the handle shows the resize cursor, a hairline on hover and a visible focus, in light and dark

    @brief:shell-polish @id:shell-4
    Scenario: The handles work from the keyboard and a double click brings back the drawn width
      Given the author focuses a handle
      When the author presses the arrow keys, Home or End
      Then the column changes width by a step, to its smallest or to its widest
      When the author double clicks the handle
      Then the column has the width the design draws

    @brief:shell-polish @id:shell-5
    Scenario: The widths are kept in the space and come back when the app is opened again
      Given the author dragged the navigator and the panel to other widths
      When the app is opened again on the same space
      Then the navigator and the panel have the widths the author chose
      And the widths are in ".vivarium/space.json" and nothing else of the space changed

  Rule: The practice guide says what it is for where it appears

    @brief:shell-polish @id:shell-6
    Scenario: The guide's screen, its empty state, its starting text and the entries that open it explain it briefly
      Given the author opens «Guía de práctica» from the foot of the navigator
      Then a guide with text shows its title and its text, with no line of introduction (PropEstados, 13 December decision)
      And with no guide the screen says in one line that the guide is what the author is practising now and how to start, with an example, and the guide the kit creates starts with that example in comments
      And the navigator's row and the library's entry carry a short hint of what the guide is for
