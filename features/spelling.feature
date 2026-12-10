Feature: Local Spanish spelling

  Spelling uses the macOS Spanish dictionary, root names and aliases, and the author space dictionary.
  Underlines never edit the manuscript. Dictionary and spelling settings are versioned through the store.

  @spelling-1
  Scenario: Spelling knows the roots (E23)
    Given the open work has a root named "Iris Calloway" with an alias
    When the author writes "Iris", "Calloway", the alias, and a word absent from the dictionaries
    Then only the unknown word has the wavy spelling underline

  @spelling-2
  Scenario: Keep a word in the author space dictionary
    When the author chooses "Añadir al diccionario propio" from an underlined word
    Then every occurrence loses its spelling underline
    And the space settings keep the word in a version
    And the word stays accepted after reopening the space

  @spelling-3
  Scenario: Underlines follow typing without changing the manuscript
    Given a misspelling follows text with accents, emoji and emphasis
    When the author edits around the misspelling and then corrects it
    Then the mark follows the misspelling until the correction
    And autosave keeps exactly the author's edits and every untouched byte

  @spelling-4
  Scenario: Turn spelling off in Settings
    Given the status bar reports a spelling error
    When the author turns spelling off in Settings
    Then the bar reports that spelling is off and the marks disappear
    And enabling spelling brings back the report and the marks

  @spelling-5
  Scenario: Check spelling without any network use
    When the system checker checks Spanish prose with outbound networking denied
    Then it reports a misspelling and no outgoing request is observed

  @spelling-6
  Scenario: Match the spelling artboards in both appearances
    When the author views a misspelling in light and dark
    Then the underline and the spelling item in the bottom bar match the artboards
    And the spelling section shows only working controls
