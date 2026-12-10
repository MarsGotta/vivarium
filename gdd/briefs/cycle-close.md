---
contract: gdd/2
id: close-and-resume
version: 5
scenarios: [close-1, close-2, close-15, close-16, close-24, close-25, close-27, close-3, close-4, close-5, close-6, close-17, close-19, close-7, close-18, close-8, close-20, close-9, close-21, close-26, close-13]
backlog: close-and-resume
---

# Close a part's cycle and pick up the thread next time

## Request

Closing a cycle updates the roots and Where we are, so the next session picks up the thread in Vivarium. Issue: #4.

## Closing it

Expected: Closing a cycle updates the roots and Where we are, so the next session picks up the thread in Vivarium.
Signal: They start the next part from Where we are without rereading the old bible or past Claude Code chats.
Where: Named 'Cycle closed' versions in the git history and the accepted close proposals in the decision log.

## Rules

- `features/close-and-resume.feature`: when the close opens and what it says without Claude Code, accepting, rejecting with the author's reason and editing its proposals, stale proposals, only Vivarium writing during the close, one named version per close even after an interrupted finish, leaving it for later, resuming at "Dónde estamos" with when it was written or edited and at the last branch, and both screens as drawn.

The product's sources: `gdd/context/v1-spec.md` (P11, P5, "Files and versions", "Decision log and voice", "On-disk format"), `gdd/context/v1-scenarios.md` (E13, E47, E48), the briefs of `review-in-the-text` (agent contract, tool server, decision log) and `check-and-publish` (marking as published), and the artboards `design/canvas/Cierre.dc.html`, `OscuroCierre.dc.html`, `Retomar.dc.html` and `OscuroRetomar.dc.html`.

## What it won't do yet

- **The close covers roots and Where we are only.** The episode plan, the voice and the practice log join the close with goal #8 and `close-plan-and-practice`.
- **Facts don't go from draft to firm.** That needs facts tied to parts, which come with goal #5.
- **Only closes save a version.** Automatic versions while writing, and reading or restoring them, come with `versions`.

## Undoing it

Undo: revert the change; every accepted proposal is a plain edit in a Markdown file and the named version is an ordinary git commit the author can see and revert. The gates use a fake Claude Code, so they cannot judge how good the real proposals are.

## Color

Yellow. It reuses the agent contract and tool server of `review-in-the-text`; its only new effect is a git commit in the author's own repository, which can be reverted.

## Gates

| Scope | Gates | Context |
|---|---|---|
| close-1 to close-12, close-15 to close-27 | `journeys`, with the fake Claude Code of `review-in-the-text` | `.agents/skills/vivarium-testing` (invariants 1, 2, 6) |
| close-13, close-14 | `design`, against the artboards rendered at the same size; the reviewer and the person compare screenshots | `design/canvas/`, `design/README.md` |
| all | `form` and `start`, as they stand | `gdd/recipes/desktop-tauri.md` |

No new gate.

## Decisions

- The close asks the agent through Vivarium's tool server with one more tool, `propose_change`, which proposes a replacement or an addition in a root or in `where-we-are.md` by quote, like a comment's proposal. Applying it goes through the engine's `store` as a splice; front matter is never rewritten.
- Pending close proposals are kept in `.vivarium/close/<the branch's path inside the work>.json` as each one arrives, so "Ahora no" and "Cerrar ciclo…" find them again without a new agent run. These writes are Vivarium's own, not the agent's.
- The debug build alone reads `VIVARIUM_DEBUG_NOW=<ISO date and time>`, under `#[cfg(debug_assertions)]`, so the checks can fix the clock the resume screen reads. The installed app has no such setting.
- "Aceptar el grupo" and the resume screen's "Ocultar" are left out of this change; the close counts only the proposals it shows.
- Finishing commits with the author's own git identity from the space's git configuration, only files of the work and its `.vivarium/decisions.jsonl`; other works' staged or unstaged changes stay as they were, and `.vivarium/index.sqlite` stays outside git.
- The last branch saved and when are kept in `.vivarium/state.json`. "Dónde estamos" says "escrito al cerrar el ciclo" with when that close finished only while its text is the one a finished close saved; otherwise it says "editado" with the time the author accepted it in an unfinished close, or the date of the commit of a hand edit. Times read as "hoy a las HH:MM", "ayer a las HH:MM", the weekday within the last six days ("el jueves a las 23:40"), or the date.
- "Más acciones del ciclo" shows only what works: "Cerrar ciclo…" and "Copiar el texto para publicar".
- With this change, the publish dialog of `check-and-publish` shows its line about the cycle close, as drawn.
- Decided by the orchestrator under the product owner's delegation of 2026-12-08 in `gdd/decisions.md`.
- The resume screen moved to the part `resume` (the product owner's split, 2026-12-09); its scenarios govern it, and this change no longer holds them.
