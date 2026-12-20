Feature: Choose the dictation language and shortcut
  The Dictado section of Settings, as AjustesSecciones draws it, lets the author change the shortcut and shows the
  language. Both are kept in the space's settings file, and every hint of the shortcut reads the one the author chose.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it

  Rule: The language drives how the dictated text is written

    @brief:dictation-settings @id:dictation-settings-1
    Scenario: The language row shows the language, starts in Spanish, and with the model keeps the choice
      Given the dictation model is not downloaded
      Then the Dictado section says «Idioma» with «Español», with nothing to choose, as AjustesSecciones draws it (R89)
      When the dictation model is downloaded
      Then the row says «Idioma» with «español» chosen, among the languages the model understands
      When the author chooses «inglés»
      Then ".vivarium/space.json" holds the language "en" and no other file of the space changes

    @brief:dictation-settings @id:dictation-settings-2
    Scenario: Spanish text gets its opening marks and tight punctuation
      Given the language is Spanish
      When the author dictates "qué hora es ? ya voy !"
      Then the text written is "¿qué hora es? ¡ya voy!"

    @brief:dictation-settings @id:dictation-settings-3
    Scenario: A text that is clearly in another language says so quietly
      Given the language is Spanish
      When the author dictates a sentence in English
      Then the text is written as it was heard
      And a notice says it seems to be in English and where to change the language

  Rule: «Cambiar» chooses the shortcut

    @brief:dictation-settings @id:dictation-settings-4
    Scenario: A new shortcut is captured, kept, and read by every hint and by the key handler
      Given the author opens Settings, on «Dictado»
      When the author presses «Cambiar» and then ⌥ D
      Then the row shows ⌥ D and «Restablecer», and ".vivarium/space.json" holds "Alt+KeyD"
      And the bottom bar shows ⌥ D
      And ⌥ D starts a dictation and ⌥ Espacio does not

    @brief:dictation-settings @id:dictation-settings-5
    Scenario: A shortcut with no modifier, or one that the app or macOS keeps, is refused with the reason
      Given the author is choosing a shortcut
      When the author presses Space alone, ⌘ Space, or ⌥ ↑
      Then each is refused with its reason and nothing is kept
      And Esc leaves the choice with the shortcut as it was

  Rule: The notice of an active dictation stands inside the text

    @brief:round-11-settings @id:dictation-settings-6
    Scenario: The notice is centred on the column the author writes in
      Given a part is open and the dictation model is downloaded
      When the author starts dictating into the text
      Then the notice «Dictando en la parte» stands at the foot of the text column, centred on it, and not on the window
