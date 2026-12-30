# Design: the exact visual specification

`design/canvas/` holds the v1 design of Vivarium, as of 24 December 2026. It holds the screens drawn until then, in light and dark. Those drawn on 27 December (Material, Discoveries, Templates, publishing the work and the tree's settings) are not in this copy: for them, follow the specification and ask. The built interface must match it 100%: layout, spacing, sizes, typography, colors, icons, copy and states. The only differences allowed are the ones decided in `gdd/context/owner-decisions.md`. Where a Kimen component cannot be made to match a drawing, the drawing wins.

## What it is

- **A de-identified copy of the product owner's design canvas.** The layout, markup, inline styles and tokens are identical to the original. Only the sample content changed. It uses the fictional work *Tidewater*, with Nora, Iris, Theo and the secret of the letters, and newly written prose of the same length. «Espacio de autora» became «Espacio de autoría». The product owner also approved a few visual fixes found by the design linter, listed in `gdd/context/owner-decisions.md`. The design linter's exceptions for this folder, each with its reason, are in `.impeccable/config.json`.
- **One artboard per file,** in the canvas's own format (`*.dc.html`). `canvas.json` lists every artboard with its title, page, position and size. The pages follow the flow: index and foundations (with how the visual views are used and the waits), first launch, library and trees, writing, review and publishing, roots and map, voice and settings, dark mode, notebook and metrics, and the work's documents. A few boards that the canvas no longer has stay in the folder, out of `canvas.json`: pieces that other boards import, and drawings of things the app still has and no newer board draws.
- **`vivarium.css` defines the design tokens.** It sets Vivarium's own tokens (`--vv-*`) and re-maps Kimen's (`--ki-*`). Read exact values from here, never by eye. One value differs from the canvas on purpose: the light `--vv-ink-3` is `#646860`, the approved contrast fix.
- **Dark artboards** (`Oscuro*.dc.html`) import their light screen and wrap it in the dark root: `class="vv-dark"`, `data-ki-theme="vivarium"` and `data-ki-color-scheme="dark"`.
- **Shared pieces** are imported with `<dc-import name="…">` from their own artboards: the title bar, the status bar and the navigator.

## What is not here

- **The Kimen bundle the canvas used.** It is a private snapshot whose npm version is unknown. Build against the version pinned in `ui/package.json`.
- **The canvas runtime** (`support.js` and the design tool's scripts). These files are a precise reference to read. The `design` gate compares the built app with them (`gdd/gates.yaml`).

## The phone and tablet design

`design/mobile/` holds the iPhone and iPad version of the design, on its own canvas page («10 · Versión móvil»). It is a de-identified copy in the same way as `design/canvas/`: the layout, markup, inline styles, tokens, icons and interface copy are identical to the original, and only the sample content changed. The story is the same fictional *Tidewater* (Nora, Iris, Theo and the secret of the letters, with the same invented episode titles and dates as the desktop copy), and the author is the same invented author as on the desktop.

- **One artboard per file,** in the canvas's own format (`*.dc.html`). `canvas.json` lists each one with its title, position and size, and holds the page's notes.
- **Naming.** `iPhone*` boards are phone screens, 393×852. `iPad*` boards are tablet screens, 1180×820. `Oscuro*` boards (`OscuroiPhone*`, `OscuroiPad*`) import their light screen and wrap it in the dark root, as the desktop ones do. Screens are numbered in their titles (P1 to P19) after the desktop pages they mirror; a few extra boards (the tree list, the roots list, the notebook home, the «Tú» tab) have no number.
- **`MovilModelo.dc.html`** (1440×920) explains where each desktop piece lives on the phone and on the tablet: the sidebar, the action bar, the chat and comments panel, the sheets, the cycle close, the author's menu, the health dot and the documents of the work.
- **`vivarium.css`** here is the stylesheet the phone and tablet boards were drawn with. It holds the same values as `design/canvas/vivarium.css`. `vivarium-movil.css` is the phone-specific one.
- **The same rules apply as for the desktop design.** The built interface matches the drawing in layout, spacing, sizes, typography, colors, icons, copy and states, and a drawing that looks wrong or ambiguous is asked about, not improved.

## How to use it

Before building or reviewing a screen, open its artboard and `vivarium.css`, and reproduce sizes, spacing, colors and type exactly. If a drawing seems wrong or ambiguous, ask instead of improving it.
