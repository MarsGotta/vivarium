---
source: Private design canvas "Vivarium · v1 macOS" by the product owner (not in this repository); text note describing what it shows
date: 2026-12-08
---

# Design canvas: what it shows

The v1 design lives in a private design canvas. A de-identified copy, with identical layout and styles and the *Tidewater* sample content, is in `design/canvas/` (see `design/README.md`); read exact values there. This note summarizes what it holds. The screens drawn until 24 December are there with their menus and their states, in light and dark; `design/README.md` says which later ones are not.

**The canvas is the exact visual specification.** The product owner decided on 2026-12-08 that the built interface must match it 100%: layout, spacing, sizes, typography, colors, icons, copy and states, in light and dark. It is not a guide or an inspiration. The only differences allowed are the ones the owner has decided since, in `owner-decisions.md`.

## Direction

- **Moss and paper.** A single accent, moss, for selection, links, focus and mentions. Ink fills the primary action.
- **Type.** Prose in Literata at 18 px. The interface uses the macOS system font.
- **Components.** Kimen web components (`ki-*`), installed in the canvas as a design system.
- **Tokens.** A `vivarium.css` file defines Vivarium's own tokens (`--vv-*`) and re-assigns Kimen's (`--ki-*`), so components take Vivarium's look without touching their CSS. Screens use no hand-written colors.
- **Dark mode.** The same tokens with other values, no pure black: window `#1B1C19`, paper `#161714`, moss `#88B897`. Paper is the darkest surface; what floats gets lighter with an edge of light. All text meets 4.5:1 or more. It is switched on with `class="vv-dark"`, `data-ki-theme="vivarium"` and `data-ki-color-scheme="dark"` on the window root.

## Pages

The first eight pages, ordered by the flow; `design/canvas/canvas.json` lists them all. Artboards are 1440 × 900 desktop screens unless noted.

| Page | Artboards |
|---|---|
| 0 · Index and foundations | Scenario index (titled "E01–E50", predates scenarios E51–E58); foundations (tokens and components); components: title bar (with the actions of what is open), status bar (saved, the AI state, Salud only when it asks), lateral with three modes |
| 1 · First launch | Welcome; connections with nothing connected; author space with a new folder; author space with an existing folder; empty library without AI; connections with Claude connected; connection states |
| 2 · Library and trees | Library with one tree; new tree step 1; new tree conversation; bring in a tree: plan; bring in a tree: proposal by groups; library and new-tree states; bring-in (migration) states |
| 3 · Writing | Resume the tree; write with the chat; focus mode; expanded chat; AI draft; read a version; write without AI (the panel says «Escribes sin IA»); listen to the part; writing menus; editor, draft and health states; chat states; navigator states (add, group, reorder); listen, norm, craft and delivery-date states; how the window is navigated (five fixed zones); the lateral in its three modes; the states of the shell (no AI, a published part, Salud, the «/» menu, deleting, the lateral when scrolling) |
| 4 · Review and publish | Review and comments; check before publishing; mark as published; cycle close; review, comment and check states |
| 5 · Roots and map | A root; new root from a template; renamed root; general map; chapter map; metrics; craft metrics by part; roots and map menus; roots, map and metrics states |
| 6 · Voice and settings | Your voice; settings: models and health; settings: remaining sections |
| 7 · Dark mode | Dark tokens, then every artboard of pages 1–6 in dark (the shell boards included). Each dark artboard imports its light screen and wraps it in the dark root, so a change to a light screen carries over. |

## Gaps the canvas fills by hand

The canvas draws several pieces by hand, with Kimen tokens: the tree, resizable panels, menus and popovers, transient notices, the proposal diff view, the streaming chat thread, the map, the floating Listen player and the craft-metric bars. When it was drawn, Kimen was believed not to have them.

That belief is superseded. `@kimen/elements` ships most of them; the pinned version is in `ui/package.json`. Build them with Kimen components only where the result matches the canvas exactly, through tokens, parts and slots. Where a Kimen component cannot be made to look and behave exactly as drawn, the canvas wins and the piece is built to match it. The editor, the Listen player, and the map if `ki-diagram` does not fit remain Vivarium's own.
