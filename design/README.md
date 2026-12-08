# Design: the exact visual specification

`design/canvas/` holds the v1 design of Vivarium. Every screen, menu and state is there, in light and dark. The built interface must match it 100%: layout, spacing, sizes, typography, colors, icons, copy and states. The only differences allowed are the copy changes listed in `gdd/context/owner-decisions.md`. Where a Kimen component cannot be made to match a drawing, the drawing wins.

## What it is

- **A de-identified copy of the product owner's design canvas.** The layout, markup, inline styles and tokens are identical to the original. Only the sample content changed. It uses the fictional work *Tidewater*, with Nora, Iris, Theo and the secret of the letters, and newly written prose of the same length. «Espacio de autora» became «Espacio de autoría». The product owner also approved a few visual fixes found by the design linter, listed in `gdd/context/owner-decisions.md`. The design linter's exceptions for this folder, each with its reason, are in `.impeccable/config.json`.
- **One artboard per file,** in the canvas's own format (`*.dc.html`). `canvas.json` lists every artboard with its title, page, position and size. The pages follow the flow: index and foundations, first launch, library and trees, writing, review and publishing, roots and map, voice and settings, and dark mode.
- **`vivarium.css` defines the design tokens.** It sets Vivarium's own tokens (`--vv-*`) and re-maps Kimen's (`--ki-*`). Read exact values from here, never by eye.
- **Dark artboards** (`Oscuro*.dc.html`) import their light screen and wrap it in the dark root: `class="vv-dark"`, `data-ki-theme="vivarium"` and `data-ki-color-scheme="dark"`.
- **Shared pieces** are imported with `<dc-import name="…">` from their own artboards: the title bar, the status bar and the navigator.

## What is not here

- **The Kimen bundle the canvas used.** It is a private snapshot whose npm version is unknown. Build against `@kimen/elements` and `@kimen/tokens` 0.10.0.
- **The canvas runtime** (`support.js` and the design tool's scripts). These files are a precise reference to read. Rendering them for visual comparison is set up with the first change that adds a visual gate.

## How to use it

Before building or reviewing a screen, open its artboard and `vivarium.css`, and reproduce sizes, spacing, colors and type exactly. If a drawing seems wrong or ambiguous, ask instead of improving it.
