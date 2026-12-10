---
contract: gdd/2
id: norm-check
version: 5
scenarios: [norm-1, norm-2, norm-3, norm-4, norm-5, norm-6, norm-7, norm-8, norm-9, norm-10, norm-11, norm-12, norm-13]
backlog: check-and-publish
---

# Check a part against the Spanish norm and fix it in one step

## Request

Before Wattpad, norm slips are fixed without AI, a second model checks continuity, and the part is copied ready to paste. Issue: #3.

This is the first part of that goal. On 2026-12-09 the product owner agreed to split the remaining goals into small changes of 4 to 8 scenarios, yellow where possible, reusing the existing gates ("si, hazlo"), and to this order ("ok"): `norm-check`, `copy-for-publishing`, `mark-published`, `mark-published-safely`. This part is "norm slips are fixed without AI": "Comprobar" finds the norm slips and "Arreglar" fixes them in one change the author can undo. The owner's list for it held nine scenarios, the check panel's look included; the first reading added four (norm-10 to norm-13) for a check with Claude Code ready, typing not yet saved, typing after a check and opening another part, which keeps the author's text safe around the fix.

## Closing it

Expected: Before Wattpad, norm slips are fixed without AI, a second model checks continuity, and the part is copied ready to paste.
Signal: Every part they publish went through Check and Copy in Vivarium, and they accept continuity comments that caught real contradictions.
Where: Each part's `x-vivarium-published` date and the accepted norm and continuity comments in the decision log.

This part alone can't close the goal: copying, marking as published and the consistency pass come with later parts.

## Rules

- `features/norm-check.feature`: the Spanish norm check without AI, which slips it finds and what it leaves alone (lists included), the one-step fix that changes only the slips and can be undone, a check that first saves pending typing and writes nothing of its own, a fix that applies only to the text its check read, and the check panel as drawn, showing only what works.

The product's sources: `gdd/context/v1-spec.md` (P10, "Spelling, norm, craft…", "On-disk format", example of a part), `gdd/context/v1-scenarios.md` (E54), the brief of `check-and-publish` (rules check-1 to check-5 and check-13 to check-16, from which these scenarios come), and the artboards `design/canvas/Comprobar.dc.html` and `OscuroComprobar.dc.html`.

## What it won't do yet

- **The check covers the norm only.** Consistency against the roots comes with a later part of goal #3; spelling, names that look like roots and the craft card come with goal #5 (`roots-as-truth`).
- **The part can't be copied or marked published from Vivarium yet.** Those come with `copy-for-publishing` and `mark-published`, next in line.
- **A check leaves no entry in the decision log yet.** `copy-for-publishing` adds the dated check and copy entries the goal's signal reads.

## Undoing it

Undo: revert the change; a fix is an ordinary edit of the part's prose, which the author can undo with Command-Z or revert in git. The gates cannot judge Spanish usage beyond the four slips the scenarios name.

## Color

Yellow. It writes only the prose the author asks to fix, through the engine's `store`, and every fix can be undone.

## Gates

| Scope | Gates | Context |
|---|---|---|
| norm-1 to norm-8, norm-10 to norm-13 | `journeys` | `.agents/skills/vivarium-testing` (invariants 1, 3, 5) |
| norm-9 | `design`, against the artboards rendered at the same size; the reviewer and the person compare screenshots | `design/canvas/`, `design/README.md` |
| all | `form` and `start`, as they stand | `gdd/recipes/desktop-tauri.md` |

No new gate.

## Decisions

- This change builds on `write-next-part`: its fixture, its gates and its debug-only settings come with it, and the checks start from its merged state. The space opens by launch argument; choosing a folder waits for `bring-in-manuscript`. Branches stay `type: Branch` with their level in `x-vivarium-level`.
- The norm rules are deterministic code in the core, with no model and no network, and the fix goes through the engine's `store` as one splice per slip, so every byte outside the slips keeps its value. The engine never re-serializes the Markdown.
- The fix is one entry in the editor's undo history; undoing it and pausing saves the previous bytes back.
- "Comprobar" first saves any typing not yet saved, as a pause would, and checks the part as saved; it writes nothing of its own. The fix compares the file with what the check read, as every save does. Any change after the check, by typing, undoing or another program, makes the result stale: the marks go, the panel asks for a new check and offers no fix. Opening another part closes the panel.
- A line opening with "- " is a Markdown list item, not dialogue, when the line right before or after it also opens with "- ", with no blank line between. A one-item list between blank lines reads as dialogue; the fix can be undone.
- Later parts change some of this, each in its own brief: `copy-for-publishing` makes every check add one entry to the decision log (replacing the decision-log clause of norm-1 and the rule that "Comprobar" writes nothing of its own), and the consistency part of goal #3 adds its step and the panel's end (replacing norm-9 and norm-10). Recorded in the answer to the clash judgment, norm-check log line 13.
- norm-10 puts a fake `claude` on `PATH` that records any start and reports itself signed in; Vivarium has no AI connection of its own before `review-in-the-text`, and this change never looks for one.
- The title bar's "Ciclo de la parte" group shows "Comprobar" where `BarraTitulo.dc.html` draws it; pressing it opens the check panel in the right panel. Only what works is shown, and each region keeps its drawn size: the panel shows the "Sin IA" step with the norm line alone, and the rest of the drawing comes with the changes that make it work. Once `write-next-part` is on main, its writing-18 no longer lists "Comprobar" among what is not shown, because this change shows it.
- How a slip is marked in the text is not drawn: it uses the canvas's wavy underline (`.vv-spell` in `vivarium.css`) on the screen only, and adds no mark to the file.
- The fixture's part 2 becomes a 410-word fictional draft with the slips the scenarios name; the part of norm-3 and the clean part of norm-4 are fixture files beside it. No real text goes in.
- Decided by the orchestrator under the product owner's delegation of 2026-12-08 in `gdd/decisions.md`.
- What this change shows of the check panel is the truth until the consistency pass arrives (check-and-publish): then the "Consistencia" step and the counts join the panel, and that change's checks role narrows norm-9 citing check-18 and check-20. Decided by the orchestrator under the product owner's delegation in gdd/decisions.md, to settle the clash at line 21 of this change's log.
