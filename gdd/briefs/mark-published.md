---
contract: gdd/2
id: mark-published
version: 5
scenarios: [publish-1, publish-2, publish-3, publish-4, publish-5, publish-6, publish-13, publish-14, publish-15]
backlog: check-and-publish
---

# Mark a part as published, with nothing in the check blocking it

## Request

Before Wattpad, norm slips are fixed without AI, a second model checks continuity, and the part is copied ready to paste. Issue: #3.

This is the third part of that goal. On 2026-12-09 the product owner agreed to split the remaining goals into small changes of 4 to 8 scenarios, yellow where possible, reusing the existing gates ("si, hazlo"), and to this order ("ok"): `norm-check`, `copy-for-publishing`, `mark-published`, `mark-published-safely`. This part brings the check's summary that blocks nothing, the publish dialog and the publication mark in the part's own file. The owner's list for it held five scenarios; publish-6 is added so that the dialog's drawn copy button is one that works, and the readings added publish-13 (an outside change while the dialog is open), publish-14 (no open comments) and publish-15 (a change landing while the mark is written, so a refused write never shows as published). That makes nine. The readings also asked for re-marking a part already published; that went to `mark-published-safely`, whose theme it is, so that no check of one part is already passing when the other is built. The new scenarios of this part are numbered after that part's (publish-7 to publish-12) so the two never share an id.

## Closing it

Expected: Before Wattpad, norm slips are fixed without AI, a second model checks continuity, and the part is copied ready to paste.
Signal: Every part they publish went through Check and Copy in Vivarium, and they accept continuity comments that caught real contradictions.
Where: Each part's `x-vivarium-published` date and the accepted norm and continuity comments in the decision log.

With this part, each published part carries its `x-vivarium-published` date. This part alone can't close the goal: the consistency pass comes with a later part.

## Rules

- `features/mark-published.feature`: the check's summary that counts only what is open and blocks nothing, the publish dialog and what it says about open comments or none, cancelling, copying from it, and marking a part as published in its own front matter as it stands when the author confirms, and nowhere else.

The product's sources: `gdd/context/v1-spec.md` (P10, "On-disk format", example of a part), `gdd/context/v1-scenarios.md` (E47), the briefs of `check-and-publish` (rules check-8, check-10 to check-12 and check-22, from which these scenarios come), `norm-check`, `copy-for-publishing` and `review-in-the-text` (comments), and the artboards `design/canvas/Publicar.dc.html`, `OscuroPublicar.dc.html`, `Comprobar.dc.html` and `BarraTitulo.dc.html`.

## What it won't do yet

- **Marking right after typing, on a read-only file, or for a part already published, isn't covered yet.** Nothing is overwritten and the part shows as published only once its file holds the mark, but the dialog doesn't say why a mark failed, words typed in the last 2 seconds may bring up the choice of which version to keep, and a part already published can't be marked again, until `mark-published-safely`, next in line.
- **Marking a part published doesn't close the cycle or firm up its facts.** The cycle close comes with goal #4 (`close-and-resume`) and facts going from draft to firm with goal #5 (`roots-as-truth`).
- **The summary counts the norm only.** "Continuidad" joins it with the consistency part of goal #3, and "Voz" with goal #8.

## Undoing it

Undo: revert the change; a part marked published keeps `status: stable` and its date in its own front matter, which the author can edit back by hand. The gates cannot see the real Wattpad; the dialog only says that Vivarium does not publish.

## Color

Yellow. It writes only the part's two front-matter lines, through the engine's `store`, and the author can edit them back.

## Gates

| Scope | Gates | Context |
|---|---|---|
| publish-1 to publish-6, publish-13 to publish-15 | `journeys` | `.agents/skills/vivarium-testing` (invariants 1, 3) |
| all | `form` and `start`, as they stand | `gdd/recipes/desktop-tauri.md` |

No new gate. The publish dialog's look is checked in `mark-published-safely`.

## Decisions

- This change builds on `write-next-part`, `norm-check` (the check panel) and `copy-for-publishing` (the copy and the reading time), and on the part of `review-in-the-text` that stores comments: publish-5 counts the part's open comments where that change keeps them. The checks start from their merged state. The space opens by launch argument; choosing a folder waits for `bring-in-manuscript`.
- Marking as published changes `status` and `x-vivarium-published` line by line in the front matter; if `x-vivarium-published` is missing, it is added just before the closing `---`. Vivarium reads the part's file when the author confirms and writes the two lines onto it as it stands then, through the engine's `store` as a splice that refuses a file changed since that read, as every write does; the engine never re-serializes the Markdown. Branches stay `type: Branch` with their level in `x-vivarium-level`.
- The title bar's "Ciclo de la parte" group shows "Marcar como publicada" where `BarraTitulo.dc.html` draws it, only for a part not yet published, and the end of the check panel shows its counts, "Nada bloquea: tú decides cuándo está lista." and "Marcar como publicada…" as `Comprobar.dc.html` draws them. Both open the publish dialog; in this change the check panel's button does so only for a part not yet published, and `mark-published-safely` lets it reopen the dialog for a published part. Once `write-next-part` is on main, its writing-18 no longer lists "Marcar como publicada" among what is not shown, because this change shows it.
- The publish dialog is drawn in `Publicar.dc.html`. It shows only what works: under "Al marcarla", only the line about open comments, and with no open comments that whole box is left out; the facts going from draft to firm and the cycle close come with their goals. Its "Copiar el texto para publicar" runs the same copy as "Más acciones del ciclo", with the reading time of `copy-for-publishing`.
- The navigator and the title bar read the part's status from its file, so a mark that was not written never shows as published. When the file changes between the read made at confirmation and the write, the `store`'s splice refuses it and nothing is retried. The debug build alone can hold that write for a moment, under `#[cfg(debug_assertions)]`, so a check can change the file in between; the installed app has no such setting.
- The summary counts open findings per label. Until other labels arrive it shows "Norma <n>", the norm slips the last check found and the author has not fixed.
- The debug build alone reads `VIVARIUM_DEBUG_NOW=<ISO date and time>`, under `#[cfg(debug_assertions)]` like `VIVARIUM_DEBUG_APPEARANCE`, so the checks can fix the date; the installed app has no such setting. Whichever of the parts that need it ships first adds it.
- With no open comments, even when the part has resolved ones, the dialog shows no "Al marcarla" box.
- Decided by the orchestrator under the product owner's delegation of 2026-12-08 in `gdd/decisions.md`.
