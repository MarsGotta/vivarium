---
contract: gdd/2
id: mark-published-safely
version: 8
scenarios: [publish-7, publish-8, publish-10, publish-11, publish-12, publish-16, publish-17, publish-18, publish-19]
backlog: check-and-publish
---

# Mark a part as published without losing a word or a date

## Request

Before Wattpad, norm slips are fixed without AI, a second model checks continuity, and the part is copied ready to paste. Issue: #3.

This is the fourth part of that goal. On 2026-12-09 the product owner agreed to split the remaining goals into small changes of 4 to 8 scenarios, yellow where possible, reusing the existing gates ("si, hazlo"), and to this order ("ok"): `norm-check`, `copy-for-publishing`, `mark-published`, `mark-published-safely`. This part makes marking as published safe: it keeps words typed a moment before, tells the truth when the part can't be written, never writes over another program's change, keeps the first publication date, and brings the publish dialog's look as drawn. In version 3, publish-9 (an outside change while the dialog is open, with nothing unsaved) went to `mark-published` as its publish-13, because that part's reading asked for it there and it ships first; from that part's reading this part takes the stable part with no date (publish-16), which belongs with keeping a first date. The change landing while the mark is written (publish-15) stays in `mark-published`, whose reading asked for it there. Version 5 answers this part's third reading: the words and the mark go to disk in one write (publish-8 now has words pending), a change lands while the confirmation is written with words unsaved (publish-17), and another program marks the part while the dialog is open (publish-18). Versions 6 and 7 answer the fourth and fifth readings with a write that fails during the confirmation and a retry from the same dialog that succeeds, the file never holding the words without the mark (publish-8, publish-19). That makes nine, one above the 4 to 8 agreed, each from a reading gap.

## Closing it

Expected: Before Wattpad, norm slips are fixed without AI, a second model checks continuity, and the part is copied ready to paste.
Signal: Every part they publish went through Check and Copy in Vivarium, and they accept continuity comments that caught real contradictions.
Where: Each part's `x-vivarium-published` date and the accepted norm and continuity comments in the decision log.

With this part, a part's `x-vivarium-published` date is the day it was first marked, so the dates the signal reads are true. This part alone can't close the goal: the consistency pass comes with a later part.

## Rules

- `features/mark-published-safely.feature`: marking as published keeps unsaved typing, shows a part as published only once its file holds the mark, never writes over another program's change made while words are unsaved, keeps a published part's publication as it stands when confirmed again, and the publish dialog as drawn.

The product's sources: `gdd/context/v1-spec.md` (P10, "On-disk format", example of a part), `gdd/context/v1-scenarios.md` (E16, E47), the briefs of `check-and-publish` (rules check-26 to check-31, from which these scenarios come), `write-next-part` (changes made outside Vivarium and failed saves) and `mark-published`, and the artboards `design/canvas/Publicar.dc.html` and `OscuroPublicar.dc.html`.

## What it won't do yet

- **Marking a part published doesn't close the cycle yet.** The cycle close comes with goal #4 (`close-and-resume`), and the dialog's line about it with that change.
- **Its facts don't go from draft to firm.** That needs facts tied to parts, which come with goal #5 (`roots-as-truth`).

## Undoing it

Undo: revert the change; a part marked published keeps `status: stable` and its date in its own front matter, which the author can edit back by hand. The gates use a read-only file and a second writer on the same Mac; they cannot see a sync service writing the folder over the network.

## Color

Yellow. It writes only the part's two front-matter lines and the words the author already typed, through the engine's `store`, and refuses to write over a change it did not see.

## Gates

| Scope | Gates | Context |
|---|---|---|
| publish-7, publish-8, publish-10, publish-11, publish-16 to publish-19 | `journeys` | `.agents/skills/vivarium-testing` (invariants 1, 3) |
| publish-12 | `design`, against the artboards rendered at the same size; the reviewer and the person compare screenshots | `design/canvas/`, `design/README.md` |
| all | `form` and `start`, as they stand | `gdd/recipes/desktop-tauri.md` |

No new gate.

## Decisions

- This change builds on `mark-published` and what it builds on; the checks start from their merged state. The space opens by launch argument; choosing a folder waits for `bring-in-manuscript`.
- Confirming writes what the editor holds and the two front-matter lines in one write through the engine's `store`: both splices are applied to the bytes it read at confirmation and the file is replaced at once, so it holds both or neither, and a later pause has nothing left to save. A failed write leaves the dialog open, and pressing "Marcar como publicada" again tries the whole write again (publish-19). The engine never re-serializes the Markdown.
- When the file changes between the read made at confirmation and the write, the `store` refuses the write and nothing is retried. The debug build alone can hold that write for a moment, under `#[cfg(debug_assertions)]`, so a check can change the file, or make its folder read-only as writing-13 of `write-next-part` does (a read-only file alone does not stop the `store`'s replace by rename), in between (as in `mark-published`'s publish-15); the checks watch the file to see that it never holds the words without the mark; the installed app has no such setting.
- When the file changed after the dialog opened and the editor holds nothing unsaved, marking writes its two lines onto the file as the other program left it. When the editor also holds unsaved words, marking writes nothing: saving them would overwrite the other program's change, so the typed words stay in the editor for the version choice of `write-next-part` (writing-11), which shows both versions.
- A part already published keeps its first `x-vivarium-published`, or none if it had none; confirming again writes nothing. This change lets the check panel's "Marcar como publicada…" open the dialog for a published part too; the title bar offers it only for a part not yet published (`mark-published`).
- The dialog's lines for a failed write and for an outside change are not drawn; they appear inside the dialog in its own text style, in the calm tone of the canvas.
- The publish dialog matches `Publicar.dc.html` and `OscuroPublicar.dc.html` in what this change shows; the editor, title bar and status bar behind it are judged by the changes that draw them.
- The debug build alone reads `VIVARIUM_DEBUG_NOW=<ISO date and time>`, under `#[cfg(debug_assertions)]` like `VIVARIUM_DEBUG_APPEARANCE`, so the checks can fix the date; the installed app has no such setting. Whichever of the parts that need it ships first adds it.
- Decided by the orchestrator under the product owner's delegation of 2026-12-08 in `gdd/decisions.md`.
