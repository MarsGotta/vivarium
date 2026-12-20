Feature: Listen to a part or selection with macOS voices

  Background:
    Given a part with several sentences is open
    And no AI is connected

  @listen-1
  Scenario: Hear the open part (E53)
    When the author presses the headphones button in the header or Option-Command-L
    Then a macOS voice reads the part and the current sentence is highlighted
    And a floating player shows playback, sentence progress, voice and speed
    And the author can pause, resume, move between sentences and stop

  @listen-2
  Scenario: Keep writing while listening
    When the author edits during a sentence
    Then the next sentence is read from the current text
    And the author's edits follow the normal save path
    And the author can click another sentence to read from it

  @listen-3
  Scenario: Hear only the selected text
    When the author selects some text and chooses Escuchar in the selection bar
    Then only the selected text is read and highlighted

  @listen-4
  Scenario: Keep the chosen voice and speed
    When the author chooses a voice and speed in the player
    Then the store records them in the author space settings
    And the choices apply the next time the author listens

  @listen-5
  Scenario: Listen locally without writing
    When the author listens without making edits or changing settings
    Then no author file changes
    And no request leaves the app

  @listen-6
  Scenario: Match the Listen artboards
    When the author listens in the light and dark appearances
    Then the headphones button, player and sentence highlight match the artboards
    And the visible regions keep their drawn dimensions and contain only working controls

  @listen-7
  Scenario: The text stays where the reading was
    Given a long part is being read, far from its start
    When the reading ends or the author stops it
    Then the part shows the place the reading reached, in the pane the author writes in, and not its beginning
