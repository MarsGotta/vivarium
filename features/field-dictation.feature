Feature: Dictate into the field that has its own microphone
  The owner decided on 2026-12-11 that every control the design canvas draws belongs to the first version, and
  scenario E34 says the transcription appears in the text field so the author can review it before sending.
  Each text field that the canvas draws with a microphone has one: the chat composer, the answer of a new tree
  and the empty branch. A microphone dictates into its own field, never into the last one the author touched.
  The audio stays on the Mac, as in dictation.feature.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the dictation model is downloaded

  Rule: The chat composer has a microphone that dictates into the composer

    @brief:field-dictation @id:field-dictation-1
    Scenario: The microphone of the chat composer dictates there, even when the caret was in the text
      Given a part is open and the caret is in the text
      When the author presses «Dictar» in the chat composer
      Then the composer shows the level bars, "Escuchando · 0:0n" and «Detener» in place of the microphone, as MenusEscribir draws it
      And the dictation notice over the text does not show
      When the author presses «Detener»
      Then the recognized text is in the chat composer, ready to review and not sent
      And the text of the part has not changed

    @brief:field-dictation @id:field-dictation-2
    Scenario: The microphone is disabled while another dictation is going
      Given a dictation started with the bottom bar's button is listening
      Then the microphone of the chat composer cannot be pressed

  Rule: The empty branch and the answer of a new tree have a microphone too

    @brief:field-dictation @id:field-dictation-3
    Scenario: The empty branch offers «Pedir borrador» and a microphone that dictates into the branch
      Given a part with no text is open
      When the author presses the microphone beside «Pedir borrador»
      And the author presses «Detener»
      Then the recognized text is in the branch, through the normal save path

    @brief:field-dictation @id:field-dictation-4
    Scenario: The answer of a new tree asks to be written or dictated
      Given the author is answering the new tree's questions
      Then the field says "Escribe o dicta tu respuesta…" and has a microphone beside the send button

  Rule: Without the model, the microphone says so and offers its card

    @brief:field-dictation @id:field-dictation-5
    Scenario: A microphone without the dictation model explains it and records nothing
      Given the dictation model is not downloaded
      When the author presses «Dictar» in the chat composer
      Then the notice "Modelo de dictado sin descargar" offers «Descargar»
      And the microphone was never opened
