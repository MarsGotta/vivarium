Feature: Settings tells whether versions are kept
  The Espacio de autoría section shows the folder, a way to show it in the Finder and the state of the versions.

  @brief:settings-space-rows @id:space-rows-1
  Scenario: The versions row says what is true
    Given a space that keeps versions
    Then the row says "Se guardan en esta carpeta" with a green dot
    Given a space that is not a git repository
    Then the row says "Esta carpeta no guarda versiones" with a neutral dot and no button that does nothing
