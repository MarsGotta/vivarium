Feature: One publication state for every part, a calendar derived from it, and text that stays locked once approved

  # Piece 2 of the plan of 2026-12-12 (what «Mírame otra vez» taught us). The orchestrator choices below are marked
  # @assumed and cite the owner decision of 2026-12-12: "build all phases tonight".

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And part 1 of chapter 5 is published and part 2 is a draft
    And the space is a git repository with no uncommitted changes

  @assumed
  Rule: A part is a draft, approved, scheduled with a day, or published with a day, and that state lives only in the part's own front matter (owner decision of 2026-12-12)

    @brief:publication-state @id:pubstate-1
    Scenario: Approving a draft writes one line in its front matter
      Given part 2 is open and is a draft
      When the author presses "Aprobar…" in its header and then "Aprobar"
      Then the front matter of "part-2.md" reads "status: approved" and every other byte of "part-2.md" and every other file of the author's text is as it was, and the part's history in the decision log says whether the second reading ran
      And the badge above its text reads "Aprobada" and the navigator marks it "aprobada"

    @brief:publication-state @id:pubstate-2
    Scenario: Scheduling an approved part gives it the day in the same front matter
      Given part 2 is approved
      When the author presses "Programar…" in its header, chooses the day 2026-12-19 and presses "Programar"
      Then the front matter of "part-2.md" reads "status: scheduled" and holds "x-vivarium-planned" with 2026-12-19, and no other byte changed
      And the header shows "Prevista: sáb 19 dic" and the badge reads "Programada"

    @brief:publication-state @id:pubstate-3
    Scenario: Clearing the day of a scheduled part makes it approved again
      Given part 2 is scheduled for 2026-12-19
      When the author clears its planned date from the header
      Then the front matter of "part-2.md" reads "status: approved" and holds no "x-vivarium-planned" line

    @brief:publication-state @id:pubstate-4
    Scenario: Marking a scheduled part as published dates it and keeps one state
      Given part 2 is scheduled for 2026-12-19 and today is 12 December 2026
      When the author confirms the publish dialog
      Then the front matter of "part-2.md" reads "status: stable" and "x-vivarium-published: 2026-12-12"
      And the badge reads "Publicada", the header no longer offers a planned date and the navigator marks it "publicada"

    @brief:publication-state @id:pubstate-5
    Scenario: Going back to a draft makes the text writable again
      Given part 2 is approved
      When the author presses "Programar…" in its header and then "Volver a borrador"
      Then the front matter of "part-2.md" reads "status: draft" and the text can be typed into

  @assumed
  Rule: Every place that shows a state reads it from that front matter and from nowhere else (owner decision of 2026-12-12)

    # 13 December decision, PropBiblioteca: the library lists no deliveries; the card of the tree says its next one.
    @brief:publication-state @id:pubstate-6
    Scenario: The navigator, the library, the metrics and the AI read the same state
      Given part 2 is scheduled for 2026-12-19
      Then the navigator marks it "programada", and the card of "Tidewater" in the library says "Próxima entrega prevista: sáb 19 dic", the day that state holds
      And the metrics' "Entregas previstas" lists it with its day and "programada", read from the same node as the navigator
      And the AI's story state names its status "scheduled", its day, and lists it on its calendar

    @brief:publication-state @id:pubstate-7
    Scenario: The state the file records is the one the app shows after another program changes it
      Given part 2 is a draft and another program sets its front matter to "status: approved"
      When the author opens part 2
      Then the badge reads "Aprobada" and the text is locked

  @assumed
  Rule: A calendar of approved, scheduled and published parts is derived from the same state (owner decision of 2026-12-12)

    @brief:publication-state @id:calendar-1
    Scenario: «Calendario» shows each part on its day, in its state
      Given part 1 is published on 2026-12-05 and part 2 is scheduled for 2026-12-19
      When the author presses "Calendario" in the title bar
      Then the view shows the month "diciembre 2026" with part 1 on the 5 marked "Publicada" and part 2 on the 19 marked "Programada"
      And an approved part without a day is listed under "Sin fecha"
      And a draft is not on it, and nothing counts days or warns

    @brief:publication-state @id:calendar-2
    Scenario: Choosing a part on the calendar opens it
      Given the calendar is open and shows part 2
      When the author chooses part 2
      Then the editor shows part 2 and the calendar is closed

    @brief:publication-state @id:calendar-3
    Scenario: A work with nothing approved says so calmly
      Given no part is approved, scheduled or published
      When the author presses "Calendario"
      Then the view says "Aún no hay partes aprobadas, programadas ni publicadas."

    @brief:publication-state @id:calendar-4 @assumed
    # Owner report of 2026-12-12: the month grids stayed 880 px wide and left the right half of a wide window empty.
    Scenario: The month grid uses the width of the view
      Given a part is scheduled
      When the author opens the calendar in a narrow and then in a wide window
      Then each month grid fills the view's width, up to a readable maximum, in seven equal columns

  @assumed
  Rule: Approved, scheduled and published text is locked; editing asks to unlock it and the unlock is recorded (owner decision of 2026-12-12)

    @brief:publication-state @id:pubstate-8
    Scenario: An approved part cannot be typed into and says why
      Given part 2 is approved
      When the author opens it
      Then a line under its title says "La parte (II) está aprobada: su texto está bloqueado." with the button "Desbloquear para editar"
      And typing into its text changes nothing and the file is as it was

    @brief:publication-state @id:pubstate-9
    Scenario: Unlocking is recorded first and then lets the author edit
      Given part 2 is approved and today is 12 December 2026
      When the author presses "Desbloquear para editar" and types a word
      Then the decision log holds one "unlock" entry for part 2 dated 2026-12-12 naming the state "approved"
      And the word is in "part-2.md" and its front matter still reads "status: approved"

    @brief:publication-state @id:pubstate-10
    Scenario: The lock comes back when the author leaves the part
      Given part 2 is approved and the author unlocked it
      When the author opens another part and then part 2 again
      Then part 2 is locked again

    @brief:publication-state @id:pubstate-11
    Scenario: A published part is locked too
      Given part 1 is published
      When the author opens it
      Then a line says "La parte (I) ya está publicada: su texto está bloqueado." with the button "Desbloquear para editar"

    @brief:publication-state @id:pubstate-12
    Scenario: The engine refuses a change to locked text even if the editor sends it
      Given part 2 is approved and not unlocked
      When a save with other words reaches the engine
      Then nothing is written and the file is byte for byte as it was
