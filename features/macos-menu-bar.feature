Feature: The macOS menu bar
  Every action of the menu bar has its shortcut and its place in the interface. The menu only says which action the author
  chose; the screen runs the same handler its button runs, and the screen tells the menu which items can be chosen.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it

  Rule: The menu bar has the menus MenusEscribir draws

    @brief:menu-bar @id:menu-bar-1
    Scenario: Vivarium, Archivo, Edición, Árbol, Ver and Ventana
      When the app is open
      Then the menu bar has Vivarium, Archivo, Edición, Árbol, Ver and Ventana in that order

    @brief:menu-bar @id:menu-bar-2
    Scenario: The Árbol menu lists the actions of the open work with their shortcuts
      Then «Árbol» offers «Nueva rama ⌘N», «Revisar ⌥⌘R», «Pedir borrador ⌥⌘B», «Comprobar antes de publicar ⌥⌘C», «Marcar como publicada…», «Cerrar ciclo…», «Guardar versión con nombre… ⌥⌘S», «Copiar el texto para publicar ⇧⌘C», «Modo foco ⌃⌘F» and «Mostrar en el Finder»

    @brief:menu-bar @id:menu-bar-3
    Scenario: An item is unavailable when its action is unavailable on screen
      Given no work is open
      Then every item of «Árbol» that acts on a work is unavailable

    @brief:menu-bar @id:menu-bar-4
    Scenario: Choosing an item runs what the button of the same action runs
      Given «Parte (II)» of chapter 5 is open
      When the author chooses «Guardar versión con nombre…» in «Árbol»
      Then the same question the cycle menu opens appears
