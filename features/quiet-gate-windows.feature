Feature: Checks that leave the author's screen alone

  Rule: Running the checks never puts a window in front of the author, never shows the app in the Dock or the app switcher, and never takes their focus

    @brief:quiet-gate-windows @id:quiet-1
    Scenario: The checks drive the app without showing it
      Given another app has the keyboard focus on the author's screen
      When the checks open the debug build with VIVARIUM_DEBUG_WINDOW set to "offscreen" on "fixtures/tidewater-space" and open part 2
      Then the app's window lies outside every screen
      And the other app still has the keyboard focus
      And the Dock shows no icon for the app
      And the app switcher does not list the app
      And part 2's first paragraph is shown in the editor

  @assumed
  Rule: An off-screen window keeps rendering and running its timers as a visible one does, so the checks see the same behavior

    @brief:quiet-gate-windows @id:quiet-2
    Scenario: The 2-second pause still saves in an off-screen window
      Given the checks have opened part 2 in the off-screen window
      When they type "Las gaviotas seguían a las barcas." at the end of its last paragraph and stop for 2 seconds
      Then "part-2.md" ends that paragraph with "Las gaviotas seguían a las barcas." within 3.5 seconds of the last key
      And the page's document.visibilityState reads "visible" from the first key until "part-2.md" changes

  @assumed
  Rule: Only a debug build reads the setting that opens the window off screen; the app the author installs opens on screen as always

    @brief:quiet-gate-windows @id:quiet-3
    Scenario: The release build has no off-screen setting
      Given the checks' harness sets VIVARIUM_DEBUG_WINDOW to "offscreen" for every whole gate, a variable of its own beside VIVARIUM_DEBUG_APPEARANCE
      When the release gate reads what the author's own build is made of
      Then the code that reads VIVARIUM_DEBUG_WINDOW sits under cfg(debug_assertions)
      And the release binary contains no "VIVARIUM_DEBUG_WINDOW" string
      And the release build's window is set to open centered on the screen and take the keyboard focus
      And the release build leaves WebKit's background throttling at its default
