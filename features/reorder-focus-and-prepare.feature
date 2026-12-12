Feature: Reorder branches, write in focus mode, and prepare a draft

  @order-1
  Scenario: Drag a part into the next chapter (E51)
    Given Tidewater has three parts in chapter 5 and an empty chapter 6
    When the author drags the handle of part (II) of chapter 5 onto chapter 6
    Then it becomes part (I) of chapter 6 and the remaining parts of chapter 5 are numbered (I) and (II)
    And reopening the work shows the new order
    And the moved file is in chapter 6 and the original prose of every part is byte-identical

  @order-2
  Scenario: Move a part down with the keyboard (E51)
    Given Tidewater has two parts in chapter 5 and an empty chapter 6
    When the author focuses part (II) of chapter 5 and presses Option+Down
    Then it becomes part (I) of chapter 6 and keeps keyboard focus

  @order-3
  Scenario: Move a part up with the keyboard (E51)
    Given Tidewater has a part in chapter 6 after the parts of chapter 5
    When the author focuses that part and presses Option+Up
    Then it becomes the last part of chapter 5 and keeps keyboard focus

  @order-4
  Scenario: A published part stays in place (E51)
    Given part (I) of chapter 5 is published
    When the author looks for its drag handle or presses Option+Down on its row
    Then it has no drag handle and neither its location nor its bytes change

  @order-5
  Scenario: Continue writing in focus mode and leave with Escape (E17)
    Given the author has a draft open
    When the author enters focus mode
    Then the same editable prose is visible without the navigator, panel, or workspace bars
    When the author presses Escape
    Then the workspace returns with the same branch open

  @order-6
  Scenario: Prepare an unfinished branch using local context (E14)
    Given an episode plan, a practice guide, and roots with relationships and timed knowledge
    When the author opens an unfinished branch with mentions
    Then the collapsible Prepare card shows the plan, planned and mentioned roots with their context at this branch, and the practice guide
    And a published branch has no Prepare card

  @order-8
  Scenario: The episode plan in Prepare is read as formatted text and never as HTML
    Given the episode plan holds bold, italics, a list, a quote and an HTML tag
    When the author opens an unfinished branch and Prepare is open
    Then the plan shows bold, italics, list items and a quote with no Markdown symbols
    And the HTML tag shows as text and nothing from the plan is executed
    And the author's files are byte-identical

  @order-7
  Scenario: Reordering, focus, and preparation match the artboards in both themes
    When the author uses the navigator, opens Prepare, and enters focus mode
    Then the working states match the light and dark artboards
