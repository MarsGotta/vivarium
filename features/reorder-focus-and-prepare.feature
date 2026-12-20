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
    Then the Preparar card above the text, once unfolded, shows the part's plan in a sentence or two, who appears, and what the author is practising now, with the whole plan and what each person knows at this branch a click away
    And a published branch has no Prepare bar

  @order-6 @assumed
  # Owner decision of 13 December (PropEscribir), replacing the one of 12 December: Preparar is only a card above the text, folded to one line; the panel has no Preparar tab.
  Scenario: Prepare is a card above the text, folded to one line, that unfolds in place
    Given an unfinished branch with a plan, planned roots and a practice guide
    Then above the text there is only a one-line card «Preparar» composed of the plan, who appears and what to practise, and the panel's tabs are only Chat and Comentarios
    When the author presses the card
    Then it unfolds in place into three short blocks, the plan, who appears and what to practise, stacked, with the text still below
    And a branch with no plan, no cast and no practice shows a calm empty state saying where each comes from

  @order-8
  Scenario: The episode plan in Prepare is read as formatted text and never as HTML
    Given the episode plan holds bold, italics, a list, a quote and an HTML tag
    When the author opens an unfinished branch, unfolds its Preparar card and asks for the whole plan
    Then the plan shows bold, italics, list items and a quote with no Markdown symbols
    And the HTML tag shows as text and nothing from the plan is executed
    And the author's files are byte-identical

  @order-7
  Scenario: Reordering, focus, and preparation match the artboards in both themes
    When the author uses the navigator, opens Prepare, and enters focus mode
    Then the working states match the light and dark artboards

  @trail-1 @assumed
  # Owner report of 2026-12-12: from a work-wide view the author could not get back to her work.
  Scenario: The title bar's trail leads back, and the open view is marked
    Given the author is in a work-wide view such as the map, opened from a part
    Then the title bar reads «<space> / <work> / <where>», the space being named by its folder because the space keeps no other name
    And the space level opens the library, the work level returns to the part that was open, and the last level is not a link
    And the buttons Mapa, Cronología, Canon, Calendario and Métricas mark the open one with aria-current and a selected state
    And pressing the marked button again returns to the editor
    And the work's title is not cut while there is room, and its full text is the tooltip

  @order-9 @assumed
  # Owner report of 2026-12-12: the editor kept scrolling past the end of the text until the whole area was blank.
  Scenario: The editor cannot scroll past the end of its text
    Given an unfinished branch with text
    When the author scrolls the editor as far as it goes
    Then the last block of text is still in view, with at most a third of the window below it
    And the editor shows a thin, calm scrollbar

  @order-10 @assumed
  # Owner report of 2026-12-12: the text column was about 560 px even on a wide window.
  Scenario: The text column grows with the editor pane
    Given the setting «Ancho del texto» is Medio, the default
    When the window is narrow and then wide
    Then the column is about seven tenths of the editor pane, never under 640 px nor over 880 px, and fills the pane on a small window
    And the header and the Preparar bar start and end with the text
    And «Estrecho» and «Ancho» keep a narrower and a wider column

  @order-11
  Scenario: Prepare finds the plan's item for the open part by the name the outline's reader recognises
    Given an episode whose plan has an item «Parte (II).» for the second part of its chapter
    When the author opens that part and unfolds the Preparar card
    Then the plan block says the item's sentences, and a plan that names its parts no way the reader recognises falls back to its first paragraph that opens with no field

