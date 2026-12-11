Feature: A comment card has a menu, and the panel filters by several labels at once

  Owner decision of 2026-12-11: every feature the design canvas draws belongs to the first version.
  EstadosRevision.dc.html draws a comment's menu and the "Etiquetas" menu.

  @commentmenu-1
  Scenario: Close a comment without applying or rejecting it (P8)
    Given an open comment on the part
    When the author chooses "Marcar como resuelto" in its menu
    Then the comment is closed with the status "resolved" and no prose changes
    And the decision is logged, and the comment shows with the decided ones

  @commentmenu-2
  Scenario: Delete a comment's record after asking, and never the prose (P8)
    Given a comment on the part
    When the author chooses "Borrar comentario" and confirms with "Borrar"
    Then the comment's record is removed from the work through the store and the decision is logged
    And the author's text is as it was, and cancelling leaves the comment as it was

  @commentmenu-3
  Scenario: Go to the fragment and copy the quote (P8)
    Given a comment that is anchored in the text
    Then "Ir al fragmento" selects it and brings its anchor into view, and is disabled for a comment that is detached
    And "Copiar la cita" puts the quote on the clipboard and changes no file

  @commentlabels-1
  Scenario: Pick several labels with their counts (P8)
    Given comments of several labels
    When the author opens "Etiquetas"
    Then each label of the kit is a checkbox with the number of comments it has in the list now
    And unchecking a label hides its comments from the list and from the count of open ones
    And the label chips beside it still pick one label or all
