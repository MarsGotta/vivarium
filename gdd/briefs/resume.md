---
contract: gdd/2
id: resume
version: 4
scenarios: [resume-1, resume-2, resume-3, resume-4, resume-5, resume-6, resume-7, resume-8, resume-9]
backlog: close-and-resume
---

# Open a work where you left it, with "Dónde estamos" on top

## Request

Closing a cycle updates the roots and Where we are, so the next session picks up the thread in Vivarium. Issue: #4.

This is the first part of that goal. On 2026-12-09 the product owner agreed to split the remaining goals into small changes of 4 to 8 scenarios, yellow where possible, reusing the existing gates ("si, hazlo"), and to the order that starts with this one ("ok"). This part is the "next session" half: opening the work shows "Dónde estamos" and offers the branch where the author left off, as drawn. The cycle close itself stays in `close-and-resume` for later parts, which drop close-10 to close-12, close-14, close-22 and close-23 and take this part's rules (the orchestrator's answer to the clash judgment, resume log line 5).

## Closing it

Expected: Closing a cycle updates the roots and Where we are, so the next session picks up the thread in Vivarium.
Signal: They start the next part from Where we are without rereading the old bible or past Claude Code chats.
Where: Named 'Cycle closed' versions in the git history and the accepted close proposals in the decision log.

This part alone can't close the goal: the signal needs the close, which a later part brings.

## Rules

- `features/resume.feature`: opening a work shows "Dónde estamos" with the day it was written or edited, offers to follow the thread at the branch whose file changed last, with when, or at none when the work has no branch, keeps what the author just typed when they follow it, and looks as drawn.

The product's sources: `gdd/context/v1-spec.md` (P2, "On-disk format"), `gdd/context/v1-scenarios.md` (E48), the brief of `close-and-resume` (rules close-10 to close-12, close-14, close-22 and close-23, from which these scenarios come), and the artboards `design/canvas/Retomar.dc.html` and `OscuroRetomar.dc.html`.

## What it won't do yet

- **There is no cycle close in Vivarium yet.** Until the close parts of goal #4 arrive, "Dónde estamos" is changed in another editor and reads "editado"; it reads "escrito al cerrar el ciclo" only after a version named "Ciclo cerrado: …".
- **Where you left off comes from the files' times.** Marking a part published counts as its last change, so "Lo último que escribiste" shows that time; after copying the folder, or a git command that rewrites the work's files, "Seguir en…" may offer a different part than the one you last wrote.
- **"Seguir en…" goes to the end of the part,** not to the sentence where you stopped typing, and "Dónde estamos" can't be hidden with "Ocultar" or edited in Vivarium yet (later parts of goal #4).

## Undoing it

Undo: revert the change; resuming reads the work's files and its git history and writes nothing in the space. The gates fix the clock in the debug build, so they cannot see a change of time zone or a clock passing midnight while the work is open.

## Color

Yellow. It only reads the author's files and git history; nothing it does writes to the space.

## Gates

| Scope | Gates | Context |
|---|---|---|
| resume-1 to resume-5, resume-7, resume-8 | `journeys` | `.agents/skills/vivarium-testing` (invariant 1) |
| resume-6 | `design`, against the artboards rendered at the same size; the reviewer and the person compare screenshots | `design/canvas/`, `design/README.md` |
| all | `form` and `start`, as they stand | `gdd/recipes/desktop-tauri.md` |

No new gate.

## Decisions

- This change builds on `write-next-part`: its fixture, its gates and its debug-only settings come with it, and the checks start from its merged state. The space opens by launch argument; choosing a folder waits for `bring-in-manuscript`.
- A finished close's version is a commit of the space whose message starts with "Ciclo cerrado: ", as `close-and-resume` names it ("Ciclo cerrado: capítulo <n>, parte <roman numeral>"). "Dónde estamos" reads "escrito al cerrar el ciclo" when the last commit that changed `where-we-are.md` is such a version and the file's bytes equal what that commit saved; its day is that commit's committer date. Otherwise it reads "editado": with the day of the committer date of the last commit that changed the file when the file is as that commit saved it, or with the day of the file's modification time when it has changed since (or was never committed). The checks prepare these histories with git directly, since the close comes later.
- The branch to follow is, of the branches the navigator lists (front matter `type: Branch` with a level the kit defines, as writing-3 of `write-next-part` counts them), the one whose file has the latest modification time, and "Lo último que escribiste" gives that time. It opens in the editor below the section, and the navigator marks it. With no branch, the section shows without its row, and the editor stays as `write-next-part` leaves it with no branch open. Vivarium writes nothing to remember it, so a writing session still leaves only the author's changes (writing-14 of `write-next-part`).
- The two lines say when as `Retomar.dc.html` draws them, by calendar day in the Mac's local time. "Dónde estamos" gives the day: "hoy", "ayer", "hace 2 días" to "hace 6 días", then the date ("el 2 de diciembre"). "Lo último que escribiste" gives the day and time: "hoy a las 19:40", "ayer a las 22:10", the weekday within the last six days ("el jueves a las 23:40"), then the date. This replaces the times of close-22, close-23 and close-14 in `close-and-resume`, which disagreed with each other and with the drawing.
- Opening the work from the library shows the resume: the "Dónde estamos" section as drawn in `Retomar.dc.html` and `OscuroRetomar.dc.html`, with the drawn icon, text and meta line, and below it the branch to follow open in the editor, with the navigator marking it. With no `where-we-are.md`, only the row with "Seguir en…" and its time is shown, in its drawn place and style. The resume belongs to opening the work: pressing "Seguir en…" or choosing a branch in the navigator leaves it. "Seguir en…" does not reopen the branch already open below: it moves the cursor, so anything typed there and not yet saved stays and is saved at the next pause, once; so opening part 2 from the navigator looks as `write-next-part` draws it. "Ocultar" is left out, and so are the mention underlines, which come with goal #5.
- The text shown is the prose of `where-we-are.md` after its front matter. Reading git history goes through the engine's `store`, as every git operation does; the core stays pure and gets the clock as a parameter.
- The debug build alone reads `VIVARIUM_DEBUG_NOW=<ISO date and time>`, under `#[cfg(debug_assertions)]` like `VIVARIUM_DEBUG_APPEARANCE`, so the checks can fix the clock; the installed app has no such setting. Whichever of the parts that need it ships first adds it.
- Decided by the orchestrator under the product owner's delegation of 2026-12-08 in `gdd/decisions.md`.
- The resume offer sits above the open part until the author follows it or chooses a branch in the navigator (resume-2, resume-9). write-next-part's design checks (writing-15, writing-18, writing-19) start from part 2 once the offer is gone; this change's checks role corrects them, citing resume-9. Decided by the orchestrator under the product owner's delegation in gdd/decisions.md, to settle the clash at line 25 of this change's log.
