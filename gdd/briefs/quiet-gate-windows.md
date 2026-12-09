---
contract: gdd/2
id: quiet-gate-windows
version: 1
scenarios: [quiet-1, quiet-2, quiet-3]
backlog: quiet-gate-windows
---

# Checks that leave the author's screen alone

## Request

"hay alguna forma que las pruebas que esté ejecutando no me estén abriendo la ventana de la app?? me entorpece" (the product owner, 2026-12-09), and "si" to opening the debug app off screen without taking focus, with WebKit's throttling turned off in debug builds only. Issue: #1.

## Closing it

Expected: The author writes Tidewater's next part in Vivarium, saved as Markdown in their own folder.
Signal: They write a whole part there without opening the cloud docs editor, and no file changes by a byte they did not edit.
Where: The author space's git history, and the revision history of Tidewater's docs in the cloud docs editor.

## Rules

- `features/quiet-gate-windows.feature`: the checks never show the app or take focus, an off-screen window behaves as a visible one, and only debug builds have the setting.

## What it won't do yet

- **The checks still run on your Mac.** They use its processor and disk while they run; moving them to another user or a virtual machine is a later choice.

## Undoing it

Undo: revert the change; the checks open the app on screen again, and nothing in the author's space is touched either way.

## Color

Yellow. It touches only the debug build and the checks' harness, never the author's files.

## Gates

| Scope | Gates | Context |
|---|---|---|
| quiet-1, quiet-2 | journeys | `tests/whole/support/app.mjs`, `src-tauri/src/shell.rs` |
| quiet-3 | release | `gdd/checks/release.sh` |

## Decisions

- The setting follows `VIVARIUM_DEBUG_APPEARANCE`: an environment variable read only under `#[cfg(debug_assertions)]`, set by the checks' harness for every whole gate.
- The window stops taking focus at start in that mode, and WebKit's background throttling is turned off for it, so the hidden-page stalls seen in write-next-part do not come back.
