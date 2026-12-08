---
contract: gdd/2
id: write-next-part
version: 5
scenarios: [writing-1, writing-2, writing-3, writing-4, writing-5, writing-6, writing-7, writing-8, writing-9, writing-10, writing-11, writing-12, writing-13, writing-14, writing-15, writing-16, writing-17, writing-18, writing-19, writing-20]
backlog: write-next-part
---

# Write the next part in a prepared author space

## Request

The author writes Tidewater's next part in Vivarium, saved as Markdown in their own folder. Issue: #1.

The person decided that this change starts from an author space already prepared in Vivarium's format. Bringing in the author's current manuscript folder is a later change of the same goal.

## Closing it

Expected: The author writes Tidewater's next part in Vivarium, saved as Markdown in their own folder.
Signal: They write a whole part there without opening the cloud docs editor, and no file changes by a byte they did not edit.
Where: The author space's git history, and the revision history of Tidewater's docs in the cloud docs editor.

## Rules

- `features/write-next-part.feature`: opening a prepared space, the navigator, saving without a button, byte-for-byte preservation, adding a branch, changes made outside Vivarium, failed saves, writing nothing else, the workspace as drawn, and showing only what works.

The product's sources: `gdd/context/v1-spec.md` (P5, "On-disk format"), `gdd/context/v1-scenarios.md` (E15, E16), `gdd/context/owner-decisions.md`, and the artboards `design/canvas/SinIA.dc.html` and `design/canvas/OscuroSinIA.dc.html` with `design/canvas/vivarium.css`.

## What it won't do yet

- **Your current manuscript can't be opened yet.** Bringing in the existing folder is the next change of goal #1.
- **Saves make no versions yet.** Until the versions change of goal #1 arrives, the space's git history only shows commits made outside Vivarium.
- **The screen is emptier than the drawing.** Only what works is shown. Underlines, spelling, the selection toolbar, roots, the map, metrics, review, voice, settings, focus and the AI arrive with their changes, each exactly as drawn.

## Undoing it

Undo: revert the change; the space keeps its Markdown files exactly as Vivarium last saved them, readable without Vivarium. The gates cannot see the real Mac window's look beyond the screenshots the reviewer and the person compare.

## Color

Red. The change sets up the project's first gates, whose configuration lives in the protected `gdd/checks/`, and it shapes the on-disk format that every later change reads.

## Gates

| Scope | Gates | Context |
|---|---|---|
| writing-1 to writing-14, writing-16, writing-17 | the floor (form, start) and the scenario checks the checks role sets up | `gdd/recipes/desktop-tauri.md`, `gdd/context/integrations-findings.md` §1, §2, §6 |
| writing-18 to writing-20 | scenario checks in WebKit that compare the built screen with the artboard rendered at the same size | `design/canvas/`, `design/README.md` |
| writing-15 | the reviewer and the person compare screenshots with the artboards; a pixel comparison waits (backlog `visual-gate`) | `design/canvas/`, `design/README.md` |

The floor goes in with this change: a form gate (Rust and UI types, lint with the complexity limits, boundaries) and a whole gate that starts the debug build on the seeded space and shows part 2's first sentence read from its file.

## Decisions

- The stack and tools are those in `gdd/recipes/desktop-tauri.md`: Tauri 2, the Rust crates core, engine and app, and Angular 22 with Kimen and TipTap core in `ui/`.
- `vivarium.yml` holds, for now, only `vivarium: 1` (the format version) and `kind: author-space`. What else it configures, and how spaces link to each other, waits for the changes that need them.
- The prepared space for checks and the start gate is the fictional *Tidewater* in `fixtures/tidewater-space/`, with the round-trip corpus beside it. No real text goes in.
- The engine reads and writes bytes; the editor never parses or serializes Markdown (`vivarium-ui`, `vivarium-engine`). Unchanged blocks keep their original bytes.
- Branches use Vivarium's own nomenclature (the product owner's correction, 2026-12-08). Every branch has `type: Branch` and its level in `x-vivarium-level`, and the kit defines the levels (`episode`, `chapter`, `part`) and their Spanish labels (Episodio, Capítulo, Parte). A branch that contains others is a folder with its own `branch.md`. A new branch is named `<level>-<n>.md`, so files stay readable without Vivarium.
- The design checks read their expected values from the artboards and `design/canvas/vivarium.css`, never from numbers copied by hand. To render an artboard they resolve its `dc-import` pieces with their props and use `@kimen/elements` 0.10.0 in place of the canvas's private Kimen bundle.
- Literata and Inter ship inside the app. Nothing is loaded from the network, although the artboards load them from Google Fonts.
- Only what works is shown (the person's yes to the orchestrator's proposal, 2026-12-08). A later change adds its controls exactly where and as they are drawn.
