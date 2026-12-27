Feature: Resuming a work where the author left it

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the work holds, at its root, "where-we-are.md" of type "State" whose text is "Nora no suelta las cartas; Iris ha visto el cordel asomar del abrigo."
    And the space is a git repository whose author identity is set
    And the clock reads Wednesday 9 December 2026 at 22:30

  @assumed
  Rule: Opening a work shows "Dónde estamos" with the day it was written, and offers to follow the thread at the branch still to publish whose file changed last, with the day and time it changed, or at no branch when the work has none; a published branch is followed only when nothing is left to publish; following it keeps anything the author typed and has not saved yet

    @brief:resume @id:resume-1
    Scenario: Resuming after the close
      Given the cycle close of part 2 was finished today at 20:05: the last commit that changed "where-we-are.md" is that close's version, "Ciclo cerrado: capítulo 5, parte II", and the file is as that commit saved it
      And of the work's branch files, "part-2.md" changed last, today at 19:40
      When the author opens the work "Tidewater"
      Then the screen shows "Dónde estamos" with "Nora no suelta las cartas; Iris ha visto el cordel asomar del abrigo." and "escrito al cerrar el ciclo, hoy"
      And it offers "Seguir en la parte (II)" with "Lo último que escribiste, hoy a las 19:40", above part 2 open in the editor, and the navigator marks part 2

    @brief:resume @id:resume-7
    Scenario: A published branch is not followed while another is still to publish
      Given "where-we-are.md" is as the commit "Ciclo cerrado: capítulo 5, parte II", made today at 20:05, saved it
      And of the work's branch files, "part-1.md" of chapter 5, which is published, changed last, today at 18:10, and "part-2.md" changed yesterday at 23:00
      When the author opens the work "Tidewater"
      Then it offers "Seguir en la parte (II)" with "Lo último que escribiste, ayer a las 23:00", above part 2 open in the editor
      And the navigator marks part 2, not part 1

    @brief:resume @id:resume-2
    Scenario: Following the thread opens the last branch and keeps what was just typed
      Given of the work's branch files, "part-2.md" changed last, and the author opened the work "Tidewater", whose screen offers "Seguir en la parte (II)" above part 2
      And in part 2 the author typed "Ahora." at the start of its first paragraph less than 2 seconds ago
      When the author presses "Seguir en la parte (II)"
      Then part 2 is open in the editor with its prose and "Ahora." where it was typed, with the cursor at the end of its last paragraph
      And the screen no longer shows "Dónde estamos" or "Seguir en la parte (II)"
      And 2 seconds later, with no more typing, "part-2.md" holds "Ahora." exactly once, at the start of its first paragraph

    @brief:resume @id:resume-9
    Scenario: Choosing a branch in the navigator ends the resume offer
      Given the author opened the work "Tidewater", whose screen offers "Seguir en la parte (II)" above part 2
      When the author chooses part 1 in the navigator
      Then part 1 is open in the editor with its prose
      And the screen no longer shows "Dónde estamos" or "Seguir en la parte (II)", and the workspace is laid out as in write-next-part's writing-15 and writing-19

    @brief:resume @id:resume-3
    Scenario: A work without "Dónde estamos" resumes at its last branch only
      Given the work holds no "where-we-are.md", and of the work's branch files, "part-2.md" changed last, today at 19:40
      When the author opens the work "Tidewater"
      Then the screen shows no "Dónde estamos" section
      And it offers "Seguir en la parte (II)" with "Lo último que escribiste, hoy a las 19:40", above part 2 open in the editor

    @brief:resume @id:resume-8
    Scenario: A work with "Dónde estamos" and no branch offers no branch to follow
      Given the work holds no branch file, and "where-we-are.md" is as the commit "Ciclo cerrado: capítulo 5, parte II", made today at 20:05, saved it
      When the author opens the work "Tidewater"
      Then the screen shows "Dónde estamos" with "Nora no suelta las cartas; Iris ha visto el cordel asomar del abrigo." and "escrito al cerrar el ciclo, hoy"
      And it offers no "Seguir en…", no branch is open in the editor, and every file of the space is byte for byte as it was

  @assumed
  Rule: "Dónde estamos" says "escrito al cerrar el ciclo", with the day that close finished, only while its text is the one a finished close saved in its version; otherwise it says "editado" with the day it last changed: the day of the last commit that changed it, or, when it has changed since that commit, the day its file changed

    @brief:resume @id:resume-4
    Scenario: "Dónde estamos" accepted in a close left for later reads as edited, on the day it was accepted
      Given the last commit that changed "where-we-are.md" is "Ciclo cerrado: capítulo 5, parte I", the finished close of part 1, made four days ago, which saved the text "Nora no suelta las cartas; Iris no se ha fijado en nada."
      And today at 21:15 the file took the text "Nora no suelta las cartas; Iris ha visto el cordel asomar del abrigo.", as when the author accepts it in a close of part 2 left for later, and no commit holds that change
      When the author opens the work "Tidewater"
      Then the screen shows "Dónde estamos" with "Nora no suelta las cartas; Iris ha visto el cordel asomar del abrigo." and "editado hoy"
      And it does not show "escrito al cerrar el ciclo"

    @brief:resume @id:resume-5
    Scenario: A hand edit saved in a commit reads as edited, on the day of that commit
      Given the cycle close of part 2 was finished three days ago, with its version "Ciclo cerrado: capítulo 5, parte II" changing "where-we-are.md"
      And on Monday 7 December 2026 at 21:50 the author changed the text of "where-we-are.md" by hand to "Nora quema las cartas.", and committed that change yesterday at 22:10 as "Retoco dónde estamos"
      When the author opens the work "Tidewater"
      Then the screen shows "Dónde estamos" with "Nora quema las cartas." and "editado ayer"
      And it does not show "escrito al cerrar el ciclo"

  @assumed
  Rule: The resume matches the design canvas, with what this change makes work, and shows the right-hand panel as it does for any open branch (owner's decision of 2026-12-11)

    @brief:resume @id:resume-6
    Scenario Outline: The resume screen looks as drawn, with the panel, in <appearance>
      Given the appearance is <appearance>, the window is 1440 by 900 points, and the clock reads Monday 7 December 2026 at 10:00
      And the cycle close of part 1 was finished on Thursday 3 December 2026, and "where-we-are.md" is as its version saved it, with the text "Nora no suelta las cartas; Iris ha visto el cordel asomar del abrigo. Falta decidir si Iris sube al faro en el capítulo 6."
      And of the work's branch files, "part-2.md" changed last, on Thursday 3 December 2026 at 23:40
      When the author opens the work "Tidewater"
      Then the "Dónde estamos" section and the editor below it match their drawing in "<drawing>" in layout, spacing, sizes, type, colors, icons and copy, with "escrito al cerrar el ciclo, hace 4 días" and "Lo último que escribiste, el jueves a las 23:40", each laid out in the column the drawing gives it, centered in the editor
      And where the drawing shows its own prose of part 2, the editor shows part 2's prose in the same place and style
      And of what the drawing shows there, it lacks only the control "Ocultar", which a later change brings, and the underlines of "Iris" and "la campana", which come with goal #5
      And the right-hand panel is shown, with its tabs "Chat", "Comentarios" and "Versiones", and the regions measure and are colored as in "<workspace>", the workspace as it is drawn with the panel, so that the editor is as wide as there and the resume card and the text keep their column inside it (the drawing "<drawing>" draws no panel, and the owner decided on 2026-12-11 that the panel is shown from the first moment)

      Examples:
        | appearance | drawing                             | workspace                        |
        | light      | design/canvas/Retomar.dc.html       | design/canvas/Main.dc.html       |
        | dark       | design/canvas/OscuroRetomar.dc.html | design/canvas/OscuroMain.dc.html |
