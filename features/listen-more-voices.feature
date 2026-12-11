Feature: Download more voices from the Listen menu
  The voice menu of the player ends with a way to the pane of System Settings where the Mac's voices are managed. The
  list is read again when the window comes back to the front.

  @listen-voices-1
  Scenario: The voice menu ends with «Descargar más voces en Ajustes del sistema…»
    Given the player is open
    When the author opens the voice menu
    Then after the voices and a divider the last item reads «Descargar más voces en Ajustes del sistema…»

  @listen-voices-2
  Scenario: The last item opens the Spoken Content pane and the reading goes on
    Given the player is open
    When the author chooses that item
    Then Vivarium asks the Mac to open the Spoken Content pane of System Settings
    And the chosen voice and the reading are unchanged

  @listen-voices-3
  Scenario: The window coming back reads the voices again
    Given the author downloaded another Spanish voice outside Vivarium
    When the window gains focus again
    Then the voice menu lists the new voice
