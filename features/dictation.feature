Feature: Dictate locally, with no AI and no audio leaving the Mac

  Background:
    Given a part is open
    And no AI is connected

  @dictate-1
  Scenario: Download the dictation model only when asked, and resume it
    When the author opens the connections and chooses to download the dictation model
    Then the dictation card states the model's size before anything is downloaded
    And the model goes into the app's own data folder, never into the author's space
    And a download that is interrupted is shown as interrupted with the size already received
    And resuming it continues from the bytes already received and ends with the model checked and ready

  @dictate-2
  Scenario: Dictate into the active field
    Given the dictation model is downloaded
    When the author presses the dictation button in the bottom bar or Option-Space
    And speaks and then stops the dictation with the same button or shortcut
    Then the recognized text is written into the field that was active: the editor at the caret, or any text field
    And the text in the editor goes through the normal save path

  @dictate-3
  Scenario: Keep the audio on the Mac and out of the files
    Given the dictation model is downloaded
    When the author dictates a phrase
    Then no request leaves the app
    And no audio file is written anywhere
    And no file of the author space changes except the saved text

  @dictate-4
  Scenario: Ask macOS for the microphone with the app's reason
    When the app is built
    Then it declares the usage description macOS shows when it asks for the microphone
    And the first dictation asks macOS for the permission
    And a denied permission is explained, with no text written

  @dictate-5
  Scenario: Explain the missing model and offer its card
    Given the dictation model is not downloaded
    When the author presses the dictation button or Option-Space
    Then a notice says the dictation model is not downloaded and offers to download it
    And choosing it opens the connections with the dictation card
    And nothing is recorded

  @dictate-6
  Scenario: Match the dictation artboards
    When the author sees dictation in the light and dark appearances
    Then the dictation card, the bottom bar's button, the dictating notice and the dictation settings match the artboards
    And they contain only working controls
