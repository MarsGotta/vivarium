Feature: The voice screen shows how often a gap appears, and the proposals the last close left

  Owner decision of 2026-12-11: every feature the design canvas draws belongs to the first version.

  @voicefreq-1
  Scenario: A gap says how often its part to cut is in the latest chapter, with no score (P14)
    Given a gap of the distance names a part to cut and its work has published parts in chapters 4 and 5
    When the author opens "Tu voz"
    Then the gap's line reads "N veces en el capítulo 5 · baja|sube|igual desde el 4", counted from the published parts
    And a gap whose work has published parts in one chapter has the count and no comparison
    And a gap without a part to cut, or whose work is not in the space, keeps the place it came from
    And no file changes

  @voicepending-1
  Scenario: Voice proposals the last close left pending are decided on Tu voz (P14)
    Given the last close of a part left voice proposals undecided
    When the author opens "Tu voz"
    Then each shows as an alert with its text, with "Aceptar" and "Rechazar", newest first
    And accepting one writes it into the voice through the same decision path as the close, and rejecting writes nothing
    And without pending proposals the screen shows no alert and the library row has no count

  @voicepending-2
  Scenario: The alert says how often the author accepted the same kind of change (P14)
    Given the author accepted voice comments of that chapter that contain the proposal's quote or cut
    Then the alert says "Lo aceptaste N de M veces en el capítulo X", counted from the decision log
