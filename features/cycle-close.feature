Feature: Closing a part's cycle and resuming the work

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the work holds "where-we-are.md" of type "State" whose text is "Nora no suelta las cartas; Iris no se ha fijado en nada."
    And the work holds the root "roots/characters/iris.md" of type "Character", titled "Iris", with a section "Hechos"
    And Claude Code is installed and reports, when asked, that it is signed in
    And the agent's close proposes adding "Se fija en el cordel del abrigo; lo deja estar." to the facts of "Iris", and replacing the text of "where-we-are.md" with "Nora no suelta las cartas; Iris ha visto el cordel asomar del abrigo."
    And the space is a git repository whose author identity is set, with no uncommitted changes

  Rule: The cycle close opens when a part is marked as published or when the author asks for it, and no proposal is applied to the author's text until the author accepts it; until then Vivarium writes only the publication and, as each one arrives, the pending proposals in ".vivarium/close/"

    @brief:close-and-resume @id:close-1
    Scenario: Marking part 2 as published opens the close
      When the author marks part 2 as published
      Then the cycle close opens with "Parte (II) publicada hoy", "Cerrar el ciclo" and "Lo que cambió en esta parte, para no perder el hilo. Nada se escribe hasta que lo aceptes."
      And it shows the group "Raíces" with the proposal for "Iris", and the group "Dónde estamos" with the new text marked against the old one, both pending
      And every file outside ".vivarium/" is byte for byte as it was, except the two front-matter lines of "part-2.md" that record the publication
      And ".vivarium/close/" holds the two proposals of part 2, pending, and nothing else

    @brief:close-and-resume @id:close-2
    Scenario: The author asks again for a close left for later
      Given part 2 was marked as published and its close was left with "Ahora no" with both proposals pending
      When the author chooses "Cerrar ciclo…" in "Más acciones del ciclo"
      Then the cycle close opens with the same two proposals, still pending
      And the agent was not started again

    @brief:close-and-resume @id:close-15
    Scenario: The author asks for the close of a published part whose close never ran
      Given "part-2.md" records part 2 as published in its committed front matter, and ".vivarium/close/" holds nothing for part 2
      When the author chooses "Cerrar ciclo…" in "Más acciones del ciclo"
      Then the agent runs once for part 2, and the cycle close opens with "Cerrar el ciclo" and the two proposals, pending
      And every file outside ".vivarium/" is byte for byte as it was

    @brief:close-and-resume @id:close-16
    Scenario: After a restart, what was accepted stays and what was pending comes back
      Given part 2 was marked as published, and in its close the author accepted the proposal for "Iris", left the "Dónde estamos" proposal pending and pressed "Ahora no"
      And Vivarium was quit and started again
      When the author chooses "Cerrar ciclo…" in "Más acciones del ciclo"
      Then the cycle close shows the proposal for "Iris" as accepted, with no "Aceptar", "Editar" or "Rechazar" on it, and the "Dónde estamos" proposal pending
      And "roots/characters/iris.md" holds "Se fija en el cordel del abrigo; lo deja estar." exactly once, and ".vivarium/decisions.jsonl" holds exactly one entry for its acceptance
      And the space's git history has no named cycle-close version, and the agent was not started again

  @assumed
  Rule: The publish dialog says the cycle close comes next, and the close opens as soon as the part is published, while the agent is still running

    @brief:close-and-resume @id:close-24
    Scenario: The publish dialog hands over to the close in view
      Given the publish dialog of part 2 is open and shows its line about the cycle close, as drawn
      When the author confirms the publication in it
      Then the publish dialog closes and the cycle close of part 2 opens in its place while the agent is still running
      And the two proposals appear in it, pending, when the agent ends

  @assumed
  Rule: When Claude Code is not available, marking a part as published still records it, and the close says so and proposes nothing; once Claude Code is available, "Cerrar ciclo…" brings the close back with its proposals, on the publication already recorded

    @brief:close-and-resume @id:close-25
    Scenario: Publishing while Claude Code is not signed in
      Given Claude Code is installed and reports, when asked, that it is not signed in
      When the author marks part 2 as published
      Then the two front-matter lines of "part-2.md" record the publication, and every other file outside ".vivarium/" is byte for byte as it was
      And the cycle close opens with "Claude Code no está disponible. La parte (II) ya está publicada; puedes cerrar el ciclo más tarde desde «Más acciones del ciclo»." and no proposal
      And ".vivarium/close/" holds no proposal for part 2

    @brief:close-and-resume @id:close-27
    Scenario: Asking again for the close once Claude Code is available
      Given part 2 was marked as published today while Claude Code reported that it was not signed in, and its close opened with no proposal
      And Claude Code now reports, when asked, that it is signed in
      When the author chooses "Cerrar ciclo…" in "Más acciones del ciclo"
      Then the agent runs once for part 2, and the cycle close opens with "Parte (II) publicada hoy", "Cerrar el ciclo" and the two proposals, pending
      And every file outside ".vivarium/" is byte for byte as it was, so "part-2.md" still records the publication exactly as it did
      And ".vivarium/close/" holds the two proposals of part 2, pending, and nothing else

  Rule: Each proposal is applied only on acceptance, changes only what it shows, and leaves an entry in the decision log

    @brief:close-and-resume @id:close-3
    Scenario: Accepting the root proposal
      Given the cycle close of part 2 is open with the proposal for "Iris" pending
      When the author presses "Aceptar" on the proposal for "Iris"
      Then "roots/characters/iris.md" holds "Se fija en el cordel del abrigo; lo deja estar." in its "Hechos" section, and no other byte of it has changed
      And ".vivarium/decisions.jsonl" ends with one entry saying that Claude proposed that fact for "Iris" and the author accepted it

    @brief:close-and-resume @id:close-4
    Scenario: Accepting Where we are keeps its front matter
      Given the cycle close of part 2 is open with the "Dónde estamos" proposal pending
      When the author presses "Aceptar" on the "Dónde estamos" proposal
      Then the text of "where-we-are.md" after its front matter is exactly "Nora no suelta las cartas; Iris ha visto el cordel asomar del abrigo."
      And its front matter is byte for byte as it was
      And ".vivarium/decisions.jsonl" ends with one entry saying that Claude proposed that text for "Dónde estamos" and the author accepted it

    @brief:close-and-resume @id:close-5
    Scenario: Rejecting a proposal writes nothing
      Given the cycle close of part 2 is open with the proposal for "Iris" pending
      When the author presses "Rechazar" on the proposal for "Iris" and gives "Todavía no lo ha visto" as the reason
      Then every file outside ".vivarium/" is byte for byte as it was
      And ".vivarium/decisions.jsonl" ends with one entry saying that the author rejected Claude's proposal for "Iris", with the reason "Todavía no lo ha visto"

    @brief:close-and-resume @id:close-6
    Scenario: Editing a proposal before accepting it
      Given the cycle close of part 2 is open with the "Dónde estamos" proposal pending
      When the author presses "Editar" on the "Dónde estamos" proposal, changes "asomar" to "salir" and presses "Aceptar"
      Then the text of "where-we-are.md" reads "Nora no suelta las cartas; Iris ha visto el cordel salir del abrigo."
      And ".vivarium/decisions.jsonl" ends with one entry saying that Claude proposed it and the author edited and accepted it

  @assumed
  Rule: A rejection records the reason the author gives, in their words, or no reason when they give none

    @brief:close-and-resume @id:close-17
    Scenario: Rejecting without a reason
      Given the cycle close of part 2 is open with the proposal for "Iris" pending
      When the author presses "Rechazar" on the proposal for "Iris" and gives no reason
      Then every file outside ".vivarium/" is byte for byte as it was
      And ".vivarium/decisions.jsonl" ends with one entry saying that the author rejected Claude's proposal for "Iris", with no reason

  @assumed
  Rule: A proposal whose text has changed since it was proposed is not applied and stays pending

    @brief:close-and-resume @id:close-19
    Scenario: Accepting a proposal whose text changed meanwhile
      Given the cycle close of part 2 is open with the "Dónde estamos" proposal pending
      And the text of "where-we-are.md" was then changed outside the close to "Nora quema las cartas."
      When the author presses "Aceptar" on the "Dónde estamos" proposal
      Then the text of "where-we-are.md" after its front matter is still "Nora quema las cartas."
      And the proposal stays pending, and the close says "El texto cambió desde esta propuesta; no se ha aplicado."
      And ".vivarium/decisions.jsonl" has no new entry

  @assumed
  Rule: Only Vivarium writes during the close: it keeps each proposal in ".vivarium/close/" as soon as the agent proposes it, the agent writes no file, and a proposal for anything but a root or "where-we-are.md" of the work is refused

    @brief:close-and-resume @id:close-7
    Scenario: The agent never writes during the close
      Given the agent's close also tries to write "roots/characters/iris.md" itself, with Claude Code's own file tools
      When the cycle close runs the agent for part 2
      Then every file outside ".vivarium/" is byte for byte as it was when the agent ends
      And ".vivarium/close/" already held the proposal for "Iris" before the agent proposed the next one, and holds both proposals, pending, when it ends

    @brief:close-and-resume @id:close-18
    Scenario: A proposal outside the work is refused
      Given the agent's close also proposes adding "Nota suelta." to "../fuera.md", outside the work
      When the cycle close runs the agent for part 2
      Then the agent is told that proposal is refused, and the close shows only the proposal for "Iris" and the "Dónde estamos" proposal
      And ".vivarium/close/" holds only those two, "../fuera.md" does not exist, and every file outside ".vivarium/" is byte for byte as it was when the agent started

  @assumed
  Rule: Finishing the close saves one named version of the work, its decision log included, with every change of the work since the last version, named "Ciclo cerrado: capítulo <n>, parte <roman numeral>", and leaves the rest of the space, staged or not, as it was

    @brief:close-and-resume @id:close-8
    Scenario: Finishing saves the named version
      Given the author marked part 2 as published and accepted the proposal for "Iris" and the "Dónde estamos" proposal, and no commit holds any of these changes yet
      When the author presses "Terminar y guardar «Ciclo cerrado: capítulo 5, parte II»"
      Then the space's git history has one new commit named "Ciclo cerrado: capítulo 5, parte II", by the author's own git identity
      And it holds the changes to "part-2.md", "roots/characters/iris.md" and "where-we-are.md", and "git status" in the space shows no change left

    @brief:close-and-resume @id:close-20
    Scenario: The version holds the work and its decision log, and leaves the rest of the space and its staging as they were
      Given the author marked part 2 as published and accepted the proposal for "Iris" and the "Dónde estamos" proposal
      And the space holds a second work "Saltmarsh", where the author staged in git a change to its "part-1.md" and left a change to its "where-we-are.md" unstaged
      And the author wrote "Idea suelta" in "notas.md", a new file of the space outside any work
      When the author presses "Terminar y guardar «Ciclo cerrado: capítulo 5, parte II»"
      Then the new commit "Ciclo cerrado: capítulo 5, parte II" holds the changes to "part-2.md", "roots/characters/iris.md", "where-we-are.md" and ".vivarium/decisions.jsonl" of "Tidewater", and nothing of "Saltmarsh" or "notas.md"
      And every file of "Saltmarsh" and "notas.md" is byte for byte as it was
      And in the space, "git diff --cached" shows the change to "part-1.md" of "Saltmarsh" and nothing else, and "git diff" shows the change to "where-we-are.md" of "Saltmarsh" and nothing else
      And "git status" in the space shows those two changes of "Saltmarsh" and "notas.md", and nothing else

    @brief:close-and-resume @id:close-9
    Scenario: "Ahora no" keeps what is pending and saves nothing
      Given the cycle close of part 2 is open with both proposals pending
      When the author presses "Ahora no" in the cycle close
      Then the space's git history has no new commit
      And the screen says nothing more about the close until the author asks for it

  @assumed
  Rule: One close saves one version: finishing again after an interrupted finish writes the version only if it is missing, and otherwise finishes the close with the version already written and leaves the history as it was

    @brief:close-and-resume @id:close-21
    Scenario: Finishing again after Vivarium stopped before writing the version
      Given the author marked part 2 as published and accepted the proposal for "Iris" and the "Dónde estamos" proposal
      And Vivarium stopped while finishing the close, before it published the named commit, and was started again
      And the author reopened the close with "Cerrar ciclo…" in "Más acciones del ciclo"
      When the author presses "Terminar y guardar «Ciclo cerrado: capítulo 5, parte II»"
      Then the space's git history has one new commit named "Ciclo cerrado: capítulo 5, parte II", the only commit with that name
      And it holds the changes to "part-2.md", "roots/characters/iris.md" and "where-we-are.md", and "git status" in the space shows no change left
      And the close of part 2 is finished with that commit, so the work now opens with "Dónde estamos" marked "escrito al cerrar el ciclo, hoy"

    @brief:close-and-resume @id:close-26
    Scenario: Finishing again after Vivarium stopped once the version was written
      Given the author marked part 2 as published and accepted the proposal for "Iris" and the "Dónde estamos" proposal
      And Vivarium stopped while finishing the close, after it published the named commit "Ciclo cerrado: capítulo 5, parte II" and before the screen received confirmation, and was started again
      And the author reopened the close with "Cerrar ciclo…" in "Más acciones del ciclo"
      When the author presses "Terminar y guardar «Ciclo cerrado: capítulo 5, parte II»"
      Then the space's git history is exactly as it was before the press, with that one commit named "Ciclo cerrado: capítulo 5, parte II"
      And "git status" in the space shows no change left
      And the close of part 2 is finished with that existing commit, so the work now opens with "Dónde estamos" marked "escrito al cerrar el ciclo, hoy"

  Rule: The close and the resume match the design canvas exactly

    @brief:close-and-resume @id:close-13
    Scenario Outline: The cycle close looks as drawn, in <appearance>
      Given the appearance is <appearance>, the window is 1440 by 900 points, and part 2 was marked as published today
      When the cycle close opens with the proposal for "Iris" and the "Dónde estamos" proposal, both pending
      Then it matches its drawing in "<drawing>" in layout, spacing, sizes, type, colors, icons and copy, with the texts of the Background and "Parte (II) publicada hoy"
      And of what the drawing shows, it lacks only the groups "Plan del episodio", "Voz" and "Bitácora de práctica" and the fact moving from "borrador" to "firme", which later changes bring, and the control "Aceptar el grupo", which this change leaves out
      And every count it shows counts only what it holds: one proposal in "Raíces", one in "Dónde estamos", two in all, both pending and none accepted

      Examples:
        | appearance | drawing                            |
        | light      | design/canvas/Cierre.dc.html       |
        | dark       | design/canvas/OscuroCierre.dc.html |
