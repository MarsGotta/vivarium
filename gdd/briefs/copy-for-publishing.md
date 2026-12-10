---
contract: gdd/2
id: copy-for-publishing
version: 4
scenarios: [copy-1, copy-2, copy-3, copy-4, copy-5, copy-6, copy-7, copy-8]
backlog: check-and-publish
---

# Copy a part ready to paste into Wattpad, and keep a record of it

## Request

Before Wattpad, norm slips are fixed without AI, a second model checks continuity, and the part is copied ready to paste. Issue: #3.

This is the second part of that goal. On 2026-12-09 the product owner agreed to split the remaining goals into small changes of 4 to 8 scenarios, yellow where possible, reusing the existing gates ("si, hazlo"), and to this order ("ok"): `norm-check`, `copy-for-publishing`, `mark-published`, `mark-published-safely`. This part is "the part is copied ready to paste", plus the dated check and copy entries in the decision log that show a part went through Check and Copy.

## Closing it

Expected: Before Wattpad, norm slips are fixed without AI, a second model checks continuity, and the part is copied ready to paste.
Signal: Every part they publish went through Check and Copy in Vivarium, and they accept continuity comments that caught real contradictions.
Where: Each part's `x-vivarium-published` date and the accepted norm and continuity comments in the decision log.

The dated check and copy entries this part adds (copy-3, copy-4) show that a part went through Check and Copy even when the check found nothing. This part alone can't close the goal: marking as published and the consistency pass come with later parts.

## Rules

- `features/copy-for-publishing.feature`: copying the whole part as the editor holds it, as HTML and plain text, with its reading time, from "Más acciones del ciclo" or ⇧⌘C; never copying over an outside change; a dated decision-log entry for every check and every copy, added after the earlier ones; and a copy that still happens, and says so, when the log can't take its entry.

The product's sources: `gdd/context/v1-spec.md` (P10, "Decision log and voice", "On-disk format"), `gdd/context/v1-scenarios.md` (E56), the briefs of `check-and-publish` (rules check-9 and check-23 to check-25, from which these scenarios come), `norm-check` (the check and its fix) and `review-in-the-text` (the decision log), and the artboards `design/canvas/MenusEscribir.dc.html` ("Más acciones del ciclo") and `EstadosOficio.dc.html` (the copy notice).

## What it won't do yet

- **The part can't be marked published yet.** That comes with `mark-published`, next in line.
- **"Comprobar" still checks the norm only,** so every check entry says that no consistency pass ran, until the consistency part of goal #3.

## Undoing it

Undo: revert the change; copying writes nothing in the space but the save of what the editor held and one line in the decision log, and a check adds only its line. The gates cannot see how Wattpad renders the pasted text; the reviewer and the person paste it once to confirm.

## Color

Yellow. It saves what the editor holds as every pause does, and only appends to the decision log; the clipboard is the Mac's own.

## Gates

| Scope | Gates | Context |
|---|---|---|
| copy-1 to copy-8 | `journeys` | `.agents/skills/vivarium-testing` (invariants 1, 5) |
| all | `form` and `start`, as they stand | `gdd/recipes/desktop-tauri.md` |

No new gate.

## Decisions

- This change builds on `write-next-part` and on `norm-check`, whose "Comprobar" and "Arreglar" copy-1 and copy-3 use; the checks start from their merged state. The space opens by launch argument; choosing a folder waits for `bring-in-manuscript`.
- The copy is made from the part's bytes on disk right after saving what the editor holds, by deterministic code with no model; the engine never re-serializes the file. It goes to the macOS clipboard as HTML and plain text through the app, never through the network.
- "Más acciones del ciclo" (the "…" at the end of the title bar's "Ciclo de la parte" group, in `BarraTitulo.dc.html`) opens its menu as drawn in `MenusEscribir.dc.html`, showing only "Copiar el texto para publicar" with its drawn shortcut ⇧⌘C, which also works. The other entries come with the changes that make them work. The notice is the one drawn in `EstadosOficio.dc.html`.
- The entries go to the work's decision log, `.vivarium/decisions.jsonl`, the append-only file of `review-in-the-text`, one JSON object per line with its date; whichever of the two changes ships first creates the file. A check entry names the branch, the count of norm warnings and whether a consistency pass ran; a copy entry names the branch. Nothing else in the space changes.
- The debug build alone reads `VIVARIUM_DEBUG_NOW=<ISO date and time>`, under `#[cfg(debug_assertions)]` like `VIVARIUM_DEBUG_APPEARANCE`, so the checks can fix the date; the installed app has no such setting. Whichever of the parts that need it ships first adds it.
- The fixture's part 2 of chapter 5 also holds "*nunca*" and "**Vance**" in its prose, and the fixture gains chapter 6 with a clean 370-word part 2 for copy-3, copy-4 and copy-6. No real text goes in.
- Copying never saves over a change made outside Vivarium: when the part changed outside while typing is unsaved, `write-next-part` already asks which version to keep (writing-11), and the copy saves nothing, copies nothing, records nothing and says so until that choice is made.
- When the decision log can't take an entry, the part is still copied and the notice says it was not recorded: the author's copy matters more than the bookkeeping. Copying again records it once.
- The notices for a refused copy and for a copy not recorded are not drawn; they follow the copy notice of `EstadosOficio.dc.html`.
- Once `norm-check` is on main, this change replaces the decision-log clause of its norm-1 and its rule that "Comprobar" writes nothing of its own: a check now adds its entry (copy-3), as recorded in norm-check's answer to its clash judgment.
- Decided by the orchestrator under the product owner's delegation of 2026-12-08 in `gdd/decisions.md`.
