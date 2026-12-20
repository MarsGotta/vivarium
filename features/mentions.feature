Feature: Find roots mentioned in a branch

  Mentions are computed from the work's root names and aliases without AI.
  An occurrence is a decoration over the author's prose, and dismissing it never edits that prose.

  Scenario: mentions-1 A mention is underlined (E18)
    Given Tidewater has the root "Nora Vance" with the alias "Nora"
    When the author writes the name or alias in a branch
    Then the occurrence has a subtle underline
    And hovering shows the root preview
    And one click opens the root

  Scenario: mentions-2 An undeclared nickname does not count (E19)
    When the author writes "Vance" and it is not the name or alias of any root
    Then it is neither underlined nor counted

  Scenario: mentions-3 Dismiss one occurrence (E20)
    Given "el papel" is an alias for the root "La nota" and appears twice in a branch
    When the author opens the menu on one occurrence and dismisses it
    Then only that occurrence stops being underlined and counted
    And the dismissal is stored in .vivarium and included in versions
    And reopening keeps the dismissal and the original prose

  Scenario: mentions-4 The count and last appearance follow the prose (E21)
    Given a root is mentioned in an earlier branch
    When the author adds a mention in a later branch
    Then the underline, count and last appearance update while writing without AI

  Scenario: mentions-5 See how many and where
    Given a root's name or aliases appear across chapters
    When the author opens the root
    Then Mentions shows the count by name and alias and the number of chapters
    And each occurrence shows its sentence and links to its branch

  Scenario: mentions-6 Rebuild the index
    Given the matches use whole words, respect Spanish accents and ignore case and Unicode composition
    And an occurrence has been dismissed
    When the author deletes the SQLite index and reopens the work
    Then the index rebuilds with the same results and the dismissal still applies
    And no index file appears in git or in versions

  Scenario: mentions-7 Match the artboards
    Then the underline, the hover preview and the Mentions section match the artboards in light and dark

  Scenario: mentions-8 A name is underlined and counted wherever the author wrote it
    Given a branch with the root "La nota" named in a paragraph, a heading, a list item, a quote and a table cell
    When the author opens the branch
    Then each of the five occurrences is underlined where it is written, and the root counts all five
    And dismissing the one in the list item stops only that one, and the prose is byte-identical
