Feature: Norm rules the author can turn off
  The five fixed rules of the Spanish norm (dialogue dash, angle quotes, opening marks, ellipsis and double space) can be
  turned off one by one in Ajustes › Ortografía (P15). A rule that is off finds nothing and fixes nothing. A question or an
  exclamation with no ¿ or ¡ in its sentence is the opening-marks slip, and its fix puts the mark before the first word of
  the clause the sign closes.

  @norm-rules-1
  Scenario: Ajustes › Ortografía has one switch per rule, all on by default
    Given a space where the author never changed the rules
    When the author opens Ajustes › Ortografía
    Then five switches are on: raya de diálogo, comillas angulares, signos de apertura, puntos suspensivos and espacios dobles

  @norm-rules-2
  Scenario: A rule turned off disappears from Comprobar and from the fix
    Given a part with a straight-quote slip and a dialogue-dash slip, and the quotes rule is off
    When the author presses «Comprobar» and then «Arreglar»
    Then only the dash slip is counted and fixed, and the quote slip keeps its bytes
    And `.vivarium/space.json` keeps the rule under norm.disabled, in a version

  @norm-rules-3
  Scenario: Turning the rule on again brings its slips back
    Given the quotes rule is off
    When the author turns it on and presses «Comprobar»
    Then the quote slip is counted again
