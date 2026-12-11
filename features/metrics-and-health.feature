Feature: Read metrics and project health without AI

  Scenario: metrics-1 See planted objects that have not returned (E22)
    Given an Object root is mentioned in an earlier chapter but in no later chapter
    When the author opens Metrics
    Then "Planted and not returned" lists the object and where it appeared
    And the metrics describe mentions by name and alias

  Scenario: metrics-2 See craft per part (E55)
    When the author chooses Craft in Metrics
    Then each part shows its reading time, sentence rhythm, dialogue ratio and most repeated words
    And the view has no score, goal or comparison

  Scenario: metrics-3 Open health from the status bar
    Given the work is missing a required file and has a malformed root
    When the author opens the health dot in the status bar
    Then each problem is listed with a fix
    And the author can keep writing

  Scenario: metrics-4 Find broken links and repeated aliases
    Given a root links to a missing target and two roots declare the same alias
    When the author opens project health
    Then both problems are listed with their source roots and a fix

  Scenario: metrics-5 Read from the index without changing the work
    When the author opens Metrics, Craft and project health
    Then the results are computed from the index without AI
    And the author's files are byte-identical
    When the index is rebuilt
    Then the results are the same

  Scenario: metrics-6 Match the artboards
    When the author views both Metrics tabs and the health dot
    Then they match the artboards in light and dark for the available features
