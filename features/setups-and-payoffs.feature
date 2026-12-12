Feature: What the story plants and what it pays

  Background:
    Given a prepared author space at "fixtures/tidewater-space" that holds "vivarium.yml" at its root
    And the work "tidewater" has threads and objects, which are roots that track return, and parts with scenes

  @assumed
  Rule: A thread, an object or a promise is a root that tracks return, with its state in its own file (abierto, cerrado or cumplido, abandonado); a payoff is the scene that names a closed root, owner decision of 2026-12-12

    @brief:setups-and-payoffs @id:setups-1
    Scenario: A payoff with no earlier setup
      Given the thread "La carta" is closed and the work names it in one scene only
      When the author opens Comprobar
      Then a card says it pays off in that part and scene, with the sentence, the scene's place and what to do
      And a thread planted in an earlier scene and closed in a later one is not found

    @brief:setups-and-payoffs @id:setups-2
    Scenario: A setup whose payoff never comes
      Given the thread "La llave" is open, named in one scene only, and parts are told after it
      When the author opens Comprobar
      Then a card says it was planted in that part and scene and has not come back
      And an open root named in the last part, or a root given up, is not found

    @brief:setups-and-payoffs @id:setups-3
    Scenario: An object is tracked like a thread
      Given the object "La cámara" is closed and the work names it in one scene only
      When the author opens Comprobar
      Then the same card says it, and the agents read it through read_setups

  @assumed
  Rule: Cronología shows the gap in the thread's span, with the quote and the place

    @brief:setups-and-payoffs @id:setups-4
    Scenario: The thread's span and card say the gap
      Given a thread has a setup with no payoff
      When the author opens Cronología and picks the thread
      Then its span carries a calm marker and its card says where it was planted, with the sentence and the place

  @assumed
  Rule: The close may propose a thread or a planting as an ordinary proposal; every editorial run can read the gaps

    @brief:setups-and-payoffs @id:setups-5
    Scenario: The close proposes a thread
      When the close's agent finds that the part plants something that must come back
      Then it proposes it with propose_change on the thread's root, and the author decides it like any other proposal

    @brief:setups-and-payoffs @id:setups-6
    Scenario: The agents read the setups and are given no way to write
      When an agent calls read_setups
      Then it receives each gap with the part, the scene, the place and the sentence, and a call with an argument is refused

    @brief:setups-and-payoffs @id:setups-7
    Scenario: Reading the setups writes nothing
      When the author looks at Comprobar, Métricas or Cronología
      Then every file of the author's folder is byte-identical
