---
name: vivarium-ui
description: Use when building or reviewing anything under ui/ in Vivarium (an Angular screen, component or service, a Kimen element, a style, a Spanish copy string, a TipTap editor extension) or when wiring the UI to an engine command or event. Covers the thin client, Kimen and tokens, the editor rules, copy, calm design and accessibility.
---

# Vivarium interface

The interface is where the author spends their writing hours, so it must be calm, fast and never in the way. Read this with:

- `vivarium-architecture` and `vivarium-domain`;
- `kimen-components` (vendored in `.agents/skills`), the reference for `ki-*` elements;
- `tiptap`, for the editor library itself;
- `angular-developer`, for Angular itself, with the overrides under "Structure".

The screens and their states are specified in `gdd/context/v1-spec.md` (P1–P28). The visual direction and tokens are in `gdd/context/design-canvas.md`.

## A thin client

- **The UI asks and listens; it never knows how.** It calls engine commands, subscribes to engine events and renders what they return. It never reads or writes files, never builds a path into the author's folder, and never talks to a model.
- **One typed client.** All calls go through the client generated from the Rust types (`vivarium-architecture`). Never call `invoke` with a hand-typed name or payload.
- **Every zone fed by the engine has its states drawn:** loading, empty, error, and the screen's own states from the spec. Anything from the engine can take time or fail.
- **Nothing blocks the editor.** AI work shows as a discreet indicator in the status bar. The author keeps typing during reviews, drafts and checks.
- **State is a mirror.** The engine is the truth. The UI keeps only view state (open panels, selection, scroll) and caches what the engine sent, replacing it when an event says it changed. Do not add a state-management library until a screen needs one, and say which.

## Structure

- **TypeScript is pinned to the 6.0.x line** (strict mode), because the lint and boundary tools do not support 7.0 yet. Do not bump it inside a product change.
- **Angular, Kimen and TipTap, nothing else** (decided by the product owner on 2026-12-08).
  - **Angular** holds the screens, services, routing and dependency injection. Its fixed structure and strict template checking give agents one way to do things and let the gates check more of it.
  - **Kimen** provides every generic component.
  - The evidence for the points below is in `gdd/context/angular-build-findings.md`.
- **Angular 22 idioms only:**
  - standalone components, signals, zoneless change detection and OnPush;
  - `input()` and `output()` functions;
  - the `@if` and `@for` control flow;
  - `strictTemplates` on.

  No NgModules, no zone.js and no RxJS-first state. Angular 22 requires TypeScript ≥6.0 and <6.1, which is the pin above.
- **Kimen through `@kimen/angular`,** pinned exactly together with `@kimen/elements` and `@kimen/tokens`. The wrapper gives type-checked bindings and form bindings. Plain `ki-*` tags under `CUSTOM_ELEMENTS_SCHEMA` are never type-checked, even with `strictTemplates`. Use them only where the wrapper lacks something, and say so in your report.
- **Engine data goes through services.**
  - One injectable service per engine capability wraps the generated client and the event subscriptions, and exposes signals.
  - Components read signals. What one screen alone shows, it may read from the engine itself, with a `resource()`, and listen to the engine to know when to read it again (`listenTo`, in `ui/src/rules/listen-to.ts`). Every write and what two screens share go through the store of their domain; `tests/whole/journeys/stores-rules.test.mjs` checks the writes.
  - What a store knows of the work it gives out with `asReadonly()`, and only the store changes it. Some stores still leave open a signal that a screen sets: do not add another.
  - Asynchronous loads use Angular's `resource()`, so every zone has explicit loading and error states.
- **Rules live outside Angular.** Formatting, mapping events to view state, and keyboard logic go in plain TypeScript modules that import nothing from `@angular/*`. The journeys named `*-rules` test them as they are, without the app, and the phone uses many of them. Components stay thin.
- **The Tauri wiring follows the official Angular template:** the dev server on `http://localhost:1420` and `frontendDist` pointing at `dist/<name>/browser`. The Content Security Policy is in `src-tauri/tauri.conf.json`; do not loosen it.
- **Where `angular-developer` says otherwise, Vivarium wins:**
  - **No Angular Aria** (Menu, Tabs, Toolbar, Tree, Grid and the rest). Use the Kimen element for each.
  - **No HTTP.** No `HttpClient`, `httpResource` or `provideHttpClient`. The only data source is the generated engine client over Tauri IPC.
  - **No spec files from the builder.** Generate code without them; tests belong to the checks role (`vivarium-testing`).
  - **No Tailwind**, because colors and type come from tokens only. **No server rendering or hydration**, because this is a desktop app.
- **Folders follow the product:**
  - `features/`, `state/`, `rules/` and `engine/client/` are divided by the domains of the engine, with the same names (`vivarium-architecture`). The interface adds four: `outside`, `review`, `settings` and `shell`.
  - `ui/src/features/<domain>/` holds the screens. Each exports only from its `index.ts`; other code imports that entry and nothing deeper.
  - `ui/src/state/<domain>/` holds the stores: the services that call the engine and expose signals.
  - `ui/src/rules/<domain>/` holds the plain logic and `ui/src/editor/` the TipTap editor. The phone uses both, so nothing in them may need Angular or Tauri.
  - `ui/src/engine/` holds the generated client, the event subscriptions and the one helper that converts UTF-16 offsets to ProseMirror positions.
  - `ui/src/copy/` holds the UI text catalog.
  - `ui/src/styles/` holds the tokens.
- **Boundaries.** The form gate (dependency-cruiser) checks that feature internals are not imported from outside and that nothing under `ui/` imports the Tauri filesystem, shell or HTTP plugins. `tests/whole/journeys/layers-rules.test.mjs` checks that a layer looks only inwards.
- **Never silence a gate from product code:** no `eslint-disable`, `@ts-ignore`, `@ts-expect-error` or `@ts-nocheck`. Split the function, or ask with `question:`.

## Kimen and the visual system

- **The design canvas is the exact specification** (product owner, 2026-12-08). Every screen must match it 100% in layout, spacing, sizes, typography, colors, icons, copy and states, in light and dark. It is not an inspiration. Its de-identified copy is in `design/canvas/`: open the screen's artboard and `design/canvas/vivarium.css`, and take exact values from there.
  - The only departures allowed are copy changes the owner has approved, listed in `gdd/context/owner-decisions.md`.
  - Where a Kimen component cannot be made to match the drawing through tokens, parts and slots, the canvas wins, and the piece is built to match it. Say so in your report.
  - Never "improve" the design. A doubt about the drawing is a `question:`, not a decision.
  - Show only what works. A control drawn for a feature that no change has built yet stays out; the region keeps its drawn size, and the change that brings the feature adds the control exactly as drawn.
  - Fonts are bundled in the app (Literata, Inter). Never load them, or anything else, from the network.
- **Kimen provides the components.**
  - Use only components listed in the pinned `@kimen/elements` release's `llms.txt`.
  - The release in use (`ui/package.json`) includes the tree, menus, popovers, toasts, split panels, the app shell, toolbars, the diff view, the conversation thread, Markdown rendering, charts and meters.
  - The spec's "Kimen: what to use and what is missing" list came from a stale inventory and is superseded.
  - Before using a component, read its contract (`kimen.dev/llms/<tag>.md`), including its "when not to use".
  - Pin Kimen to an exact version; it is pre-1.0 and releases weekly.
- **What Kimen lacks:**
  - Something generic is added to Kimen itself, not built inside Vivarium.
  - Something only Vivarium needs, such as the floating Listen player or the map, is an Angular component built for that one use.
  - Do not add options for uses Vivarium does not have.
- **Colors and type come from tokens only.** `vivarium.css` defines Vivarium's tokens (`--vv-*`) and re-maps Kimen's (`--ki-*`), so components take Vivarium's look without touching their CSS. A hand-written color, font size or spacing value in a component is a bug.
- **Direction: moss and paper.**
  - Moss is the single accent, for selection, links, focus and mentions. Ink fills the primary action.
  - Prose defaults to Literata at 18 px, bundled with the app and never loaded from a font CDN. The author can change the font and width of the text, and the size of the whole app, from 80 % to 200 %, in Settings (P15): a layout has to hold at every size. The interface uses the macOS system font.
- **Dark mode uses the same tokens with other values.** It switches with `class="vv-dark"`, `data-ki-theme="vivarium"` and `data-ki-color-scheme="dark"` on the window root. The default appearance follows the system and changes live, without a restart. Every text meets 4.5:1 contrast in both themes.

## The editor

- **TipTap is the editor.** Use only open-source `@tiptap/*` packages, each pinned to an exact version, and upgrade only through the round-trip corpus. Kimen's Markdown component renders chat text; it never shows or edits branch prose.
- **No Tiptap Pro, Cloud, Collaboration, Comments, AI, Snapshot or Mention extensions.** Comments, versions, drafts and proposals are Vivarium's own: engine data plus decorations. Mentions are decorations, never Mention nodes, which serialize as shortcodes (`integrations-findings.md` §2). Ignore the `tiptap` skill's references on those topics.
- **The editor neither parses nor serializes Markdown.**
  - Do not install `@tiptap/markdown` or `tiptap-markdown`. Its parser deletes words: a paragraph starting «No.» or «Ya.» loses its first word. Its serializer is not byte-stable (`integrations-findings.md` §2).
  - The engine sends each branch as blocks (block id, source byte range, inline content as editor JSON) and receives the changed blocks back.
  - Another route needs the editor prototype to pass the Spanish round-trip corpus first.
- **The editor edits every Markdown block kind it can model** (owner decision of 2026-12-12): headings, bullet, ordered and task lists, quotes, tables and fenced code, with bold, italic, strike-through, inline code and links as marks. They are drawn formatted, never as raw syntax, and typing Markdown converts on the fly through input rules; the «/» menu inserts them. The engine alone reads and writes the Markdown, and a block the author did not change keeps its bytes.
  - A block the editor cannot model (scene break, HTML, footnote definition, underlined heading) is shown read-only, carries its original bytes, and is never dropped or rewritten. A scene break is taken away only through the engine's join of two scenes.
- **Front matter never enters the editor.** The engine splits it off; root fields are edited in the root's form, not as text.
- **Underlines are decorations, never marks:** mentions, spelling, norm warnings, comment highlights and AI proposals. A decoration changes nothing in the document, so the text the author owns stays clean.
- **The browser's own spellcheck is off.** Set `spellcheck="false"` on the editor and on prose inputs, and turn off autocorrect and autocapitalize. WKWebView's checker cannot learn root names (E23). Spelling underlines come only from the engine.
- **AI drafts are proposal blocks.** A draft shows as a distinct block with its note on top. The save path skips it, and the author's edits inside it update the proposal (`vivarium-domain`). It becomes ordinary text only when the author accepts it.
- **Each editor instance gets its own configuration.** No shared singletons between instances.

## Copy and language

- **The UI ships in Spanish in v1.** Every user-facing string lives in the copy catalog (`ui/src/copy/`), never inline in a component, so that another language is a new catalog.
- **Kit words come from the kit.** Root types, branch levels (episodio, capítulo, parte), the kit's name and lens names come from the kit's data with their Spanish labels, never from `ui/src/copy/`. The catalog holds only kit-free text, such as «Ramas · {levels}».
- **The botanical vocabulary is product copy:** Árbol, Semilla, Rama, Raíz and Especie. Each term carries a "?" with its definition and sits next to a plain word that comes from the kit. Hoja and Bosque are not used in v1.
- **Verbs stay plain:** escribir, revisar, publicar. Error messages say what happened and what the author can do, without blame and without technical words.
- **Calm copy.** No exclamation-mark cheerleading, no urgency. A planned date is shown, never counted down.
- **Naming the AI services.**
  - Copy may say in plain text that Vivarium runs Claude Code («a través de Claude Code»). Never use Claude, Claude Code or Anthropic as part of a Vivarium feature name.

## Calm by design

The interface has none of these: word counters, streaks, goals, scores, progress-to-goal bars, badges for productivity, red overdue states, or notices that interrupt. The one exception is «Dónde estamos», where the author chose (19 December 2026) to see today's words against the usual length, the week's parts, the pace forecast and the buffer, in calm words and never in red. Metrics describe the text ("menciones por nombre y alias", reading time, sentence rhythm) and never grade it. A notice that stays (usage limit, lost connection, conflict) is quiet and says how to continue.

## Accessibility

- **Use Kimen elements as they are;** they expose their native role. In Vivarium's own Angular components, use native `<button>`, `<a>` and labelled inputs. Never put click handlers on a `div`, and never nest a native button inside a Kimen one.
- **Keyboard first:**
  - the navigator moves with arrow keys and reorders with ⌥↑ and ⌥↓;
  - every action in a menu has a keyboard path;
  - focus is always visible.
- **Give every icon-only button an accessible name.** This covers the microphone, the headphones and the "?".
- **Respect reduced motion.** Nothing essential is conveyed by color alone.

## Performance

- **Manuscripts are long.**
  - Send only the changed paragraph to the engine and apply its per-paragraph results. The UI never computes mentions, spelling or metrics itself.
  - Virtualize long lists (mentions, versions, comments).
  - Never re-render the whole editor for a side-panel update.
- **Debounce what follows typing,** such as saves and recalculations. Never debounce the typing itself.
