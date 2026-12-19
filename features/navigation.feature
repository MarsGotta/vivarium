Feature: Moving between places
  One place stands in the centre of the workspace at a time: a part, a root, the Cuaderno, a view of the work or a page of
  the author space. Whatever the author opens takes the place of what stood there, from wherever they open it.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And «Parte (II)» of chapter 5 is open

  Rule: A page of the author space and a view of the work give way to each other

    @brief:space-navigation @id:navigation-1
    Scenario: «Tu voz» over the map, then «Mapa» from the lateral
      Given the author opened «Mapa» from the lateral
      When the author chooses «Tu voz» in the space menu at the foot of the lateral
      Then the voice stands in the centre and the map is gone
      When the author chooses «Mapa» in the lateral
      Then the map stands in the centre and the voice is gone

  Rule: The row menu's «Abrir» brings the part into the centre, even when it is the part open

    @brief:space-navigation @id:navigation-2
    Scenario: «Abrir» on the open part while the map stands in the centre
      Given the author opened «Mapa» from the lateral
      When the author chooses «Abrir» in the row menu of «Parte (II)»
      Then «Parte (II)» is in the editor and the map is gone

  Rule: «Atrás» passes over a place that is gone

    @brief:space-navigation @id:navigation-3
    Scenario: «Atrás» right after deleting the open part
      Given the author went from «Parte (II)» to «Mapa», then to «Parte (I)», then back to «Parte (II)»
      When the author deletes «Parte (II)» from its row menu, and «Parte (I)» opens in its place
      And the author presses «Atrás» once
      Then the map stands in the centre: the deleted part and the part the author is in are passed over
