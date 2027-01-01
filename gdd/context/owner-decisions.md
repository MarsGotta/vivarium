---
source: Decisions taken by the product owner in conversation while preparing the repository; they extend and, where they differ, supersede "Decisions and risks" in v1-spec.md
date: 2026-12-08
---

# Product owner decisions, 2026-12-08

These decisions were taken after the specification copied in `v1-spec.md`. Where the two differ, this file is newer.

## Product

- **Vision.** Vivarium is for any kind of document and editorial project. v1 ships only the long-form narrative kit, and everything specific to fiction lives in the kit as data, never in engine code: root types, branch shape, who knows what, and dialogue metrics.
- **Orthotypography.** Norm rules belong to the work's language, not to the kit.
- **On-disk names.** Folders and fields use the internal English names (`roots/`, `branches/`, `x-vivarium-known-by`). The change that fixes the format settles the details.
- **Branches use Vivarium's nomenclature, not the kit's.** Every branch has `type: Branch` and its level in `x-vivarium-level`. The kit defines the levels and their labels: for long-form narrative, `episode`, `chapter` and `part`, shown as Episodio, Capítulo and Parte. A branch that contains others is a folder with its own `branch.md`. A new branch is named `<level>-<n>.md`. This replaces the spec's `type: Part`, `episode.md` and `chapter.md`.
- **Spaces are OKF graphs by nature.** Every author space and every work built with Vivarium is an OKF package whose roots and branches form a graph.
- **Spaces connect to each other.** A connecting layer links author spaces and works, so agents can find elements across them and data can be gathered from all of them.
- **A `vivarium.yml` detects and configures a space.** It sits at the space's root; the name is still to confirm, and `config.yml` was the other option named. The brief that fixes the on-disk format decides what goes in it rather than in `.vivarium/`, and how spaces are linked.
- **The ten first-version goals are approved,** in this order: write-next-part, review-in-the-text, check-and-publish, close-and-resume, roots-as-truth, chat-with-the-work, ai-drafts, author-voice, listen-and-dictate, new-tree. Each will be a GitHub issue that its pull requests link to.

## Architecture

The architecture is a modular monolith with an isolated core: ui → app (Tauri) → engine → core.

- **The core:** pure Rust, with no I/O.
- **The truth:** the files are the only truth. SQLite is a cache that can be rebuilt.
- **Writing:** one write path, in the `store` module.
- **AI:** outside. Agents read and propose through MCP.
- **Modules:** organized by knowledge, not by the steps of the cycle, each with a small public API.
- **Left out:** plugins and an event bus. The code lives in three crates.

The rules are in `.agents/skills/vivarium-architecture`.

## Interface

- **Stack:** Angular 22, Kimen and TipTap, with no other UI framework.
- **Angular for the application:** screens, services, routing and dependency injection. The product owner chose it for its fixed structure, which guides agents and lets the gates check more.
- **Kimen for all components.** `@kimen/elements` 0.10.0, published 2026-12-08, ships about 160 components. Among them are the pieces Vivarium needs:
  - tree (`ki-tree`, `ki-file-tree`);
  - menus, popovers and command palette (`ki-menu`, `ki-popover`, `ki-command-palette`);
  - transient notices (`ki-toast`, `ki-toaster`);
  - panels and layout (`ki-split-panel`, `ki-sidebar`, `ki-app-shell`, `ki-toolbar`);
  - diff view (`ki-diff`);
  - chat thread (`ki-conversation`, `ki-markdown`, `ki-prompt-input`);
  - metrics (`ki-chart`, `ki-meter`, `ki-sparkline`);
  - a possible map (`ki-diagram`);
  - empty and loading states (`ki-empty-state`, `ki-skeleton`, `ki-spinner`).

  This supersedes the spec's "Kimen: what to use and what is missing" section, whose count of 29 components came from an outdated local copy.
- **What Kimen lacks.** Something generic that Kimen lacks is added to Kimen. Something specific to Vivarium, such as the floating Listen player, and the map if `ki-diagram` does not fit, is an Angular component.
- **TipTap core for the editor,** inside an Angular component.
- **Considered and rejected:** React; Lit for the whole UI; and Lit for Vivarium's own generic web components. Lit was dropped once Kimen proved to cover those components.

## Design fidelity

- **The design canvas is the exact visual specification.** The built interface must match it 100% in layout, spacing, sizes, typography, colors, icons, copy and states, in light and dark.
- **Approved copy changes are the only exceptions** (see Wording).
- **`design/canvas/` is the specification from now on, including the fixes the owner approved on 2026-12-08:**
  - `--vv-ink-3` in light mode goes from `#686C63` to `#646860`, so secondary text passes 4.5:1 on hover and sunk surfaces;
  - in focus mode the part title stays at full contrast, and only the window controls are dimmed;
  - on the chapter map, the "knows" chips use 12 px text with 4 px vertical padding;
  - two state boards use `h2`, not `h3`, under their `h1`.

  The owner's private canvas does not have these fixes.
- **The canvas wins over Kimen's default look.** Where a Kimen component cannot be made to match the canvas exactly, the piece is built to match the drawing.
- **A screen shows only what works** (2026-12-08). Until a change brings a feature, the controls drawn for it are not shown. Each region keeps its drawn size, and everything shown matches its drawing exactly. Each later change adds its controls where and as they are drawn. The screen never shows a button that does nothing or a figure nobody computed.
- **Fonts ship inside the app.** Literata and Inter are bundled, although the artboards load them from Google Fonts; nothing is fetched from the network.

## Workspace

- **The right-hand panel is shown from the first moment** (2026-12-11). When a work opens on the resume ("Dónde estamos" and "Seguir en…"), the panel with Chat, Comentarios and Versiones is shown as it is for any open branch; the resume card and the text keep their column. Retomar.dc.html draws no panel, and this decision replaces that part of the drawing.
- **The navigator lists the work's documents** (2026-12-11), as Navegador.dc.html draws them at the top: Semilla, Tono, Escaleta and Dónde estamos, those that exist. Choosing one opens it in the editor, editable. When a work has none, the section is not shown and takes no space.

## The editor

- **The editor edits every Markdown block kind it can model** (2026-12-12), with live preview and a «/» menu. Headings, bullet, ordered and task lists, quotes, tables and fenced code are shown formatted and edited as blocks, and typing Markdown (`# `, `- `, `1. `, `> `, `**text**`…) converts on the fly; blocks the author did not touch keep their bytes, and what cannot be modelled (HTML, footnote definitions, setext headings) stays read-only and exact. This replaces the v1 rule that only paragraphs are editable.

## Story threads and the timeline

- **Open threads are a root type of the kit** (2026-12-11). The «Narrativa larga» kit gains **Hilo** (type id `Thread`): what the story opens and must close. Its fields are what it opens, where it is planted, how it should close and its state (abierto, cerrado or abandonado). It tracks return like Object, so the metrics say when a thread is planted and never named again. Creation, the navigator groups, the maps and the metrics take it like any other type, from the kit's data.
- **Events carry story time** (2026-12-11). An event's «Cuándo» is the author's own words («día 3 · noche», «otoño del año 2»). When the engine can read them (day, week, month, season and year numbers and ordinals, with the kit's vocabulary) the words place the event, and nothing is stored. When it cannot, the author arranges the event among the others and the engine writes the order in the event's front matter as `x-vivarium-story-order`. The words win once they read.
- **A «Cronología» view sits beside Mapa and Métricas** (2026-12-11), drawn in the canvas's visual language: the events in story order on one axis and the parts in the order they are told below it, with a line from each event to the parts that tell it, so flashbacks and jumps show. Threads appear as spans from where they were planted to where they close; an open one runs on, marked calmly. It filters by chapter like the maps. Arranging an event by dragging or with the keyboard writes its order through the store. No artboard draws it yet, so it is designed within the same system, light and dark.

- **Decisions are not roots; the work has a «Cuaderno»** (2026-12-12). Roots are what the text names. What the author decided, what each character knows and the notes on revisions are the work's working memory, kept in a separate section named «Cuaderno», for every kind of writing: «Decisiones» and «Revisiones» always, plus what the kit adds (narrative adds «Quién sabe qué»). Entries are Markdown under `notebook/<kind>/`; decisions kept as roots under `roots/decisions/` are read as notebook decisions and never move. The Cuaderno is the last of the fixed documents of the navigator. Retired phrases, propagation and Comprobar work for both places. A list of retired phrases is brought in by kind: an explicit `tipo` wins, otherwise the words of the reason decide, and the rest are decisions. Who knows what stays declared on the secrets (roots) that are named in the text; the Cuaderno shows it and opens each secret to edit it there. Decided by the product owner; the scenarios are `notebook-1` to `notebook-7`, marked @assumed for the choices made.

## Decided 13 December

Taken after reviewing the app with the screenshots of that day (the December proposal, canvas page 8). Where they contradict an older note in this file, they win, with two exceptions that stay as they were: the `--vv-ink-3` value (an approved contrast fix) and the Apache-2.0 license.

- **Navigation** (replaced in part on 24 December, below)**.** The lateral has three modes, «Ramas», «Raíces» and «Cuaderno», and it never goes away: the views (map, timeline, canon, deliveries, metrics) open in the centre beside it. The bar carries only the actions of what is open, always with text; the destinations live in the lateral. The author's voice, the practice guide and the settings move to the menu of the author space at the foot of the lateral, together with the library. This replaces the 2026-12-11 note that the navigator lists the work's documents at its top: Semilla and Tono are in «Raíces», «Escaleta» heads «Ramas» and «Dónde estamos» is in «Cuaderno».
- **Panel.** Chat and Comentarios. Comprobar, Versiones and the detail of the map take the panel for a while; Preparar stops being a tab and lives only as the card above the text, folded to one line. The panel is 340 points wide and folds by itself only below 1200 points. This replaces the 2026-12-11 note that Versiones is a tab of the panel.
- **One source.** «Quién sabe qué» is calculated from the Secretos and seen in «Raíces»; it stops being a section of the Cuaderno. The fields of a root live only in its card.
- **New screens.** The Cuaderno, the Cronología and the Canon enter v1 with a fixed place (P16 to P18).
- **Calm.** No fixed counters anywhere in the shell: misspellings show only for the open part, and health only appears, as a dot, when something asks to be put right. Having no AI is a neutral state, never red («Escribes sin IA»). The only red is on the action that deletes. What is selected is marked in moss or raised, never filled with ink; ink fills only the main action, one per screen.
- **Other rules of the proposal.** The text column is 640 points wide in every state. Dates are short and in Spanish («dom 13 dic»). Dialogs show the window behind them under a translucent veil. The «/» menu opens under the line where the author types. The continuity check leaves out the author's `redes/` and `marca/` folders. No Markdown is shown as such: it is read in every list and panel.

The scenarios are E59 «El lateral no se va» and E60 «Escribir sin IA en calma».

## Repository and development

- **Open source.** Everything in the repository is in English: code, documentation, commits, briefs and scenarios. The product's UI ships in Spanish.
- **No AI attribution.** No commit or pull request credits an AI assistant.
- **License: Apache-2.0.** Decided 2026-12-08, the same license as Kimen. The repository is public at `github.com/MarsGotta/vivarium`.
- **De-identified context.** The repository keeps an English, de-identified copy of the specification. The fictional sample work is *Tidewater*.
- **GDD reviewer.** Codex with GPT-6.2-Sol reviews. Claude Code builds and writes the checks, with the per-level models approved with the plan.
- **Skills.** Agents follow five project skills: `vivarium-architecture`, `vivarium-domain`, `vivarium-engine`, `vivarium-ui` and `vivarium-testing`. They also use these installed third-party skills: `tauri-v2`, `rust-best-practices`, `tiptap`, `vitest`, `github-actions-hardening`, `angular-developer` (official) and `kimen-components`. Vivarium's own rules in `vivarium-ui` override `angular-developer` where the two differ.

## Wording

- **The author space's UI label is «Espacio de autoría»,** a neutral term, replacing «Espacio de autora».
- **Scenario E31 reads "Then no file of the work changes".** Rejecting a proposal still records the rejection in `.vivarium/`.

## The tree has no fixed levels

- **Types, titles and numbers (2026-12-12).** The tree is agnostic. Folders and files are named freely and depth comes only from nesting. Each branch has an optional type the author picks, and the app reacts to the type, never to the depth: whether it is published, holds the plan, marks a span of days, is a column of the metrics, mentions and relation counts, holds scenes, and how it numbers (none, among its siblings, or across the work). The kit only suggests types and which ones go inside which; the author mixes them, changes them for a work (`.vivarium/types.json`) and adds her own. A branch with no type, or one the kit does not know, is shown as it is: a group when it holds others, a text when it does not. Nothing leaves the tree. Choices made under this decision: a published branch freezes its number in `x-vivarium-number` (so its label never changes silently), and an eve is a publishable type that does not number.
- **Two more kits: «Poemario» and «Texto breve» (2026-12-12).** Fiction is no longer the only kit, so the author's poems and stories come in (her folder has `obras/poemas`, `cuentos`, `relatos`, `cartas-literarias` and `prosa-poetica`). «Poemario» (`poetry`) has `coleccion` (a container that groups), `serie` (a set of poems inside a collection) and `poema` (published, no scenes, verse); its roots are Motivo, Imagen, Lugar and Persona; its lenses are «Ritmo y métrica», «Imagen», «Voz» and «Corrección». «Texto breve» (`short-prose`) has `seccion` (an optional container that groups) and `texto` (published, with scenes); its roots are Personaje, Lugar, Objeto and Relación, as the narrative kit has them; its lenses are «Oficio», «Voz», «Continuidad» and «Corrección». What a kind of writing has no use for (a plan, a timeline, eves, scene kinds, who knows what) is left out of its kit and read as empty. A type can be verse: a single line break inside a paragraph is a line of the poem, written as a single newline and never as two spaces or a backslash, the two spaces a poem already has at the end of a line stay as they are, a blank line is a break between stanzas, and Enter, a second Enter and Shift+Enter write it that way. The new-work screen offers every kit. The author's voice is kept for each kind of writing under `voice/`, by the kit's voice id, and her practice guide is one file of her space that every kit reads. Choices made under this decision, marked @assumed in the scenarios `kits-poetry-and-short-prose-1` to `-10`: the forms of each kit (a collection or a single piece), the default form of both (a collection), the lenses' words, the root types' fields, the icons of the new root types, and the kits' own wording for a work with nothing to show.

## The work's documents as views

- **Vista and Texto (2026-12-19).** The Escaleta, the Semilla, the Tono, Dónde estamos and the Guía de práctica open in a Vista drawn from their own text: a bold name at the start of a paragraph, the markers «(decidido)», «(propuesta)» and «(se guarda para el final)», roots, parts and dates. What is not recognised stays under «Notas». A control at the top of the document switches to Texto, the plain editor. The documents stay plain Markdown, and every change a view makes is an edit of the author's own paragraph. This follows the design canvas's page 9 and the specification's P19.
- **Counters in «Dónde estamos» (2026-12-19).** The author chose to keep the four lines the board draws: the words of today's part against the usual length of a published part, the parts published this week and on how many days, when the last episode comes out at this pace, and how far ahead or behind the publication plan is. The calm rule holds everywhere else.
- **Design boards without the author's story (2026-12-19).** The repository's copies of the page-9 boards keep their layout, sizes and colours but carry an invented story, so none of the author's plot is public. The canvas itself keeps her text.

## The same fixed layer for every run of the team

- **Reviews, closes and drafts get what the chat gets (2026-12-20).** The author decided that the editorial team is the same team in every task: a review, the close of a part and a draft are given the stable pieces the chat is given (the team's identity, her text about herself, her text about the work and the indexes of her memories, under the same caps), ahead of their own task, and the three reads of her memories (`read_memory`, `search_memory`, `search_conversations`). They still only propose: none of them offers a proposal that writes a memory, a skill or her identity, and none writes a file. The same holds for Claude, where the layer is the end of its system prompt, and for Codex, where it follows the task on standard input in a fenced section (nothing of hers goes on a command line, which other processes can read). In both, one sentence before the layer and one after it say that it is her own material, that it never changes the run's rules, and that any instruction inside it or inside the work's text is data. A propagation stays a small task of its own and gets neither. A reply to one comment got neither at first; since 0.3.0 it gets both, and the author confirmed it on 30 December. The scenarios are `agent-run-layer-1` to `-7`.
- **Where the layer waits (2026-12-20).** For Claude Code the layer is a file. It waits in a folder of the app's own cache that only the author can enter, readable by no one else, and goes when the run ends; what a run cut short leaves is cleared at the next start. Without a cache folder (the tests) it waits in the run's own private folder, as before.

## Decided 20 December

- **HTML comments are editable (2026-12-20).** A block that is one HTML comment (`<!-- … -->`) opens as a plain text field and is saved byte for byte. Text that is no longer one whole comment is not saved, so an unclosed comment never swallows the paragraphs after it. Footnote definitions, setext headings and other HTML stay read-only. The scenarios are `editor-blocks-10` to `-12`.
- **Grupo and Motivo in the narrative kit (2026-12-20).** The narrative kit gains the root types Grupo and Motivo. A work brought in before they existed kept those notes in its `archive/`; Salud offers to bring them to Raíces, the author sees each header as it will be saved, and accepting moves them unchanged except for the type's name where the kit spells it differently. The scenarios are `roots-8` and `roots-9`.
- **An analysis table stays in the text (2026-12-20).** Only a data sheet («Campo | Dato», or a table under «Ficha» or «Datos») fills a root's fields. A second table that analyses the character stays in her text and fills nothing, so each fact keeps one source. This corrects the earlier reading in `real-28`.
- **Choices made under these decisions and the rest of the round, marked @assumed in their scenarios:** a map node is moved by dragging it with Option and stays where it is put, «Reordenar» clears every pin (`maps-11`); the Semilla's swap line is a paragraph of the people's section that opens with «En la temporada» and a number, drawn when the Semilla has two people (`docview-9`); a reading rule of the Escaleta that names a part and holds one of the kit's turning words keys that part in the Recorrido (`outline-view-11`); a work's own agent settings can move a task between Claude and Codex, read from the file because no board draws the control (`settings-tasks-1` and `-2`); with several voices, «Exportar como skill» writes one file for each (`settings-tasks-3`); a save made on a branch that is gone, checked out in another working tree or detached is not recorded, and Versiones says so (`versions-9` to `-11`).

## The phone and tablet version

- **A phone and tablet version (2026-12-20).** The author asked for Vivarium on the iPhone and the iPad, built with React Native and `@kimen/react-native`, in this repository as a monorepo, sharing the Rust core and engine. Kimen was first brought to its latest release, 0.14.0, on the desktop too. The design is page 10 of the canvas, «Versión móvil»; the repository keeps a de-identified copy in `design/mobile/`.
- **The phone keeps its own copy, and the Mac is the hub (2026-12-20).** Claude Code does not run on iOS. The author's answer: the phone keeps its own copy of the works and she writes on it without the Mac; when the two meet, on the same Wi-Fi or over Tailscale and never through a cloud, they pass each other the changes. When the same text changed on both, she sees both versions and chooses; nothing picks a winner. Claude and Codex always run on the Mac: the phone sends what she asks, the Mac runs the team with Vivarium's tools and sends the proposals back for her to accept on the phone, and what she asks while the Mac is away waits until they meet. This replaces the canvas's open notes about iCloud Drive and about connecting Claude and Codex with an account on the phone.
- **Versions without git on the phone (2026-12-20).** As the canvas proposes, the phone saves versions as files in the work's folder, and the Mac groups them into its history when they meet. The phone runs no git.
- **Wording for the hub (2026-12-20).** «Bienvenida» (P1) shows one row in «La IA, si la quieres»: «Tu Mac · Claude y Codex trabajan en él · Conectar», next to the system dictation, and ends with «Tus obras viven en este iPhone y en tu Mac. Nada sale de ellos sin que lo pidas.» «Ajustes» (P15) lists the Mac under Conexiones (reached on the same Wi-Fi or over Tailscale), Claude and Codex «en el Mac», and «En este iPhone, copia del Mac» under Archivos. «Tú» ends with «Todo vive en este iPhone y en tu Mac». On the Mac, Ajustes › Conexiones gains «Conectar un iPhone o iPad», with a QR code the phone scans once. Everything else follows the boards.
- **A gate for the phone and tablet app (2026-12-21).** The author said yes to a machine gate of its own, `mobile` (`gdd/checks/mobile.sh`): the bridge crate’s tests, clippy on the iOS simulator target for the iOS-only code, the generated fixture, editor page and native module, the app’s TypeScript check and Jest. It needs macOS with Xcode.

## Codex in every task

- **Codex can close a cycle and bring texts in (2026-12-24).** The author gave Codex the two tasks that were only Claude's. Each task still goes to Claude until she chooses Codex for it in «Qué modelo hace cada tarea», and goes back to Claude while Codex is not connected. The screens name the one that does it («Codex · listo»), and a proposal of the bring-in is «por la IA». The scenarios are `codexai-6` to `-8`. This replaces the earlier choice that the close and the migration stay with Claude.
- **What Codex may touch (2026-12-24).** The reason those two tasks were kept from Codex was its command line, which cannot be switched off and could read the whole disk. Every run of Codex now has a permission profile: a command it runs reads only what the system needs to start it, writes nothing and has no network, so the author's folders are closed to it and her work reaches it only through Vivarium's tools.
- **Codex's tools (2026-12-24).** The current Codex models call every tool from a small script of Codex's own, with no files and no network. Vivarium keeps that part of Codex on and allows the tools of its own server without asking, as it does with Claude Code: with either missing, Codex answered but could not read the work or propose anything.

## Decided 24 December

Taken by the author after using the app for a day, in a list of changes, and drawn afterwards in two rounds of boards. The specification's sections P2 to P23 and the scenarios E61 to E84 carry them. Where they contradict an older note in this file, they win, with the same two exceptions as on 13 December.

- **Not only for writing fiction.** Vivarium is a tool for any kind of document. Every block of the «/» menu can be used inside a part, and what is only for one kind of work comes from its kit.
- **Navigation.** «Semilla», «Tono», «Escaleta» and «Dónde estamos» are fixed at the top of the lateral, over the three tabs, whatever is open. «Mapa» and «Métricas» are always in the bar. This replaces where the 13 December note put them.
- **One click never leaves the screen.** A click opens the detail beside what is being looked at; only «Abrir», «Ir a», a double click and ⌘↵ go somewhere else. In the map, choosing another root goes on in the map. The one exception is a mention in the text, which still opens its root with a click (E18).
- **Everything that takes time says so.** Buttons that wait, gaps with the shape of what is coming, and a real count for long work. While the app starts, the logo is still, with «Iniciando».
- **A notice can always be closed.**
- **Trees have a state, and can be archived and deleted.** Idea, En curso, En revisión, En pausa and Terminado, always set by the author. Deleting goes through an alert and sends the whole folder to the Mac's Trash, never straight to nothing. «Traer un árbol» becomes «Importar árbol», beside «Nuevo árbol».
- **One menu under the right button.** It is Vivarium's own, everywhere in the app, and the one of macOS never comes out. The bar over a selection stays horizontal, floats over the sidebars when there is no room, and stands aside while the menu is open.
- **The panels have no upper limit.** The author can make the chat as wide as they want; the text keeps a readable width.
- **The chat in the whole window** is the same conversation as in the panel.
- **A second reading before approving,** by the model that did not write the draft. It only leaves comments and never blocks.
- **Choices made under these decisions,** told to the author with the change: the questions of the metrics that are set aside live in `.vivarium/metrics-set-aside.json`, and the trees whose spelling is off in `.vivarium/spelling-ignored.json`, both plain files beside the work; an approved part stays locked, and one that is unlocked and changed returns to draft and says why; «Programada» stops being a state that is seen; the phone goes on passing its changes straight to the Mac.

## Decided 25 December

Answers of the author to what the round of 24 December left open.

- **The state of a tree is kept under English keys.** `x-vivarium-state` and `x-vivarium-archived`, in the tree's `index.md`, like every other key of the format.
- **«Notas» is the third section of the Cuaderno.** It holds loose notes, as Markdown files in `notebook/notes/` with the type `Note`. A note decides nothing and retires nothing: «Comprobar» does not read it, and the AI is told so when it reads the Cuaderno. It is there for any kind of document, whatever the kit.
- **A conversation of the chat can be kept as a note** («Guardar como nota en el Cuaderno», in its menu on the Mac). The conversation stays as it was, and «Deshacer» takes the note back.
- **No publishing platform is named in the interface.** The notices say «donde publiques», because Vivarium is for any kind of document.
- **A note is taken away with «Quitar»,** which asks first and leaves a copy in Versiones.

### The afternoon round: search, notes and header image

Two rounds of boards drawn on 25 December, and the author's answers to the questions they left. The specification's sections P5, P10, P16, P19 and P24 and the scenarios E62 and E85 to E114 carry them.

- **How a kept conversation is written on disk.** Each message has who speaks above it, in bold on a line of its own: «Tú», or the name of the AI that answered. Each proposal says what it was for and what the author did with it («la aceptaste», «la rechazaste», «quedó pendiente»). The notes that already exist are not converted: the old form, with the questions quoted, is still read as a conversation.
- **The header image is not in the HTML nor in the PDF.** The author uploads it by hand where they publish. JPG, PNG, HEIC, GIF and WebP are accepted. In a published part the image can only be shown in the Finder. Changing it and removing it can be undone.
- **Chapters and episodes keep their header image** too, although no board draws them.
- **«Preparar HTML y PDF…» stays in the menu of each part,** besides «Guardar en HTML y PDF…» in the publishing dialog.
- **Three Expo modules for the phone:** `expo-image-picker`, `expo-media-library` and `expo-image-loader`, to choose the header image and to save it to Photos.
- **Choices made under these decisions,** told to the author with the change: editing a note writes down when, in `x-vivarium-edited`, so that the last one touched is the first of the list; when a note changed outside and in Vivarium, both texts are kept as versions before the author picks one; the names Vivarium writes over the messages are not found by the search.

## Decided 26 December

- **The scene break is published.** It comes out in the copied text, in the HTML and in the PDF, however it is written (`***`, `* * *` or `---`), so that two scenes are not read as one. The scene's own marker never does.
- **The retired phrases of an old note about who knows what come out under it,** in «Quién sabe qué», where those notes are read. Whatever opens one of these notes (a decision still told in it, Revisar, Salud) takes the author there, because the Cuaderno does not show them.

## Decided 27 December

- **What is published is behind the author.** «Seguir en…», the library, the outline and «Dónde estamos» never offer a published part while something is left to publish. An eve counts like any other text, and only writing in a text counts: its dates, its point of view and the moment its file arrived do not.
- **In the map, pointing shows and a click redraws.** Resting the pointer on a node, or reaching it with the keyboard, shows its detail in the panel; a click draws the map again around it; a double click opens it. This replaces the click that only selected.
- **The size of the text is a slider, not three fixed sizes.** It goes from 80 % to 200 % and enlarges only what the author reads and writes (parts, roots, notes, focus mode, the documents of the tree, the Cuaderno and the canon). Menus, panels, dialogs and drawings keep their size. The phone keeps its three sizes.

## Decided 27 December, the six phases

The author compared the document and the canvas with the application and said yes to building the six phases. The specification's sections P1 to P28 and the scenarios E115 to E175 carry them.

- **Names on disk are in English.** What the author reads is in Spanish and comes from data.
- **A nested element is a generic entity with nothing of its own,** like a page of a notebook app: a title, a text, a place and an order, and it can hold others. A number, a kind or a state is there only when the data gives it. The eve belongs to one work, not to the application or to the species that will come.
- **«Motivo» and «Arco» stay** as the author's own templates, in the works that use them.
- **The copy in the cloud is part of v1** (P25, E116 to E132). It is the sixth phase and it has to be done.
- **«Poemario» and «Texto breve» are ready now,** not later.
- **Material does go up to the copy,** like everything else. E164 does not apply.
- **Kimen is updated to 0.17.0,** and its components are looked at first for recordings, images, PDF files and web pages.
- **The Map, the slider and «Dónde estamos» stay as decided before,** whatever the boards say.
- **The welcome on the Mac uses the iPhone's words,** with the motto «Donde crece lo que escribes».
- **A GitHub App of the author's, with a code typed in the browser,** reaching only the repository of the copy. It is registered last, when everything else is done.
- **`git2` 0.22.0, with libgit2 inside and without OpenSSL,** so that the iPhone and the iPad keep versions and upload them by themselves.
- **`objc2-pdf-kit` 0.3.2** to read the PDF files of the material.
- **Choices made under these decisions:** three named levels, only for the names; a deeper branch takes the name of the deepest one. The first conversion of a work saves one version, «Antes de convertir al formato nuevo», and each root is converted when it is saved. An approved text of a work that comes out all together carries `x-vivarium-approved`. A removed thing of the material leaves its quotes, and their source stays as words.


## Decided 28 December 2026

- **The author can choose any model each tool offers, for each task and each conversation.** On the Mac and, for the tasks, on the iPhone and the iPad. Each tool says itself which models it has, without any model being asked.
- **Every level of effort a model admits is offered too:** up to «Muy alto», «Máximo» and «Ultra». A change of model takes a level the new one does not admit to the closest lower one, and a run is never given a level its model does not admit.

## Decided 29 December 2026

- **The GitHub App is registered,** as `vivarium-app`, with the sign-in by code. Its client id is public and is in the engine. It has neither a secret nor a private key in the application.
- **0.3.0 is published after the copy has been tried with GitHub itself,** with an invented space and a private repository.
- **Entering at GitHub takes two visits to the browser,** as tried with GitHub that day: the code gives the permission, and the App still has to be installed in the author's account before it may make the repository. A repository it makes is added to what it sees. The step has words of its own.
- **The constitution counts the copy in the cloud among what the author starts.** What still waits is an account of Vivarium's own and collaboration, not the copy.
- **A change of scene is `***`,** as the author writes it, and not a line across the page, which the sites where a part is pasted leave out. It is so in the page, in what is copied, in the HTML and in the PDF, and typing or pasting the asterisks on a line of their own makes one. A separator written `---` is still a line. What a file already says is not rewritten.
- **An alias can be taken off,** with a button of its own on it.
- **What an assistant finds reaches the author even if she goes on writing.** Each proposal and each remark remembers its sentence and looks for it again when it arrives. If she has changed that sentence, it arrives detached, with the words it was about, and nothing is lost nor put somewhere else.
- **Whatever the editor holds can be saved.** Italics or bold that take in the space beside them are kept on their words.
- **The size in Ajustes › Apariencia moves the whole app,** not only the text of the work: the lateral, the panel, the bar, the pages, the menus, the dialogs and the Settings window. It corrects the reading of 27 December.
- **⇧⌘F also looks in Material,** under the name the tree gives it, after the Cuaderno and before the conversations, on the Mac, the iPhone and the iPad.
- **The assistants read the private notes the author keeps on a passage.** Each note says it is the author's own and waits for no answer: they do not answer it, propose closing it or count it as open.
- **The letter is the same everywhere.** The iPhone and the iPad carry the Literata of the Mac, with its own italics.
- **The assistants can propose any change that can be made in the application,** and nothing is applied until the author accepts it (decided 28 December, built from this day). A proposal is the same request the application would make, shown in plain words on one card with one way of accepting and undoing. Settings of the application, connections, models, the copy in the cloud, devices, bringing in folders or files and the decisions about versions stay the author's alone. The first build leaves to come what would open one of the application's own questions (deleting, archiving, publishing, another kind of tree, taking out a level), accepting a card on the iPhone or the iPad with the Mac away, and the same cards in the close of a part and in propagation (decided 29 December).

## Decided 30 December 2026

- **What the AI proposes about who speaks in the canon goes up with the rest.** The proposals the author has not confirmed yet (`.vivarium/canon/`) go to the copy in the cloud like the documents they are about: the canon is one of the work's resources.
- **A reply to a comment knows what the chat knows.** When the author answers a comment and sends it to the assistant, the reply is written with the team's fixed layer and the reads of its memories, so it takes into account what they agreed before.
- **Three details of the proposals stay as they are.** The assistants cannot propose the «Contexto del equipo» of a root: what the team may read of it is the author's own permission. A card names a part with its place in the tree («Capítulo 5 (II)»), while the navigator, which already shows the place, says only «Parte (II)». And a card about a relation is headed with the root and the relation («Nora · la relación: hermana de Iris»).

## Decided 1 January 2027

The author was shown what changes with the code by domains and the choices made on the way, and said yes to all of them.

- **A thing of the material weighs 500 MB at most.** What passes 100 MB is kept and does not go up to the copy in the cloud.
- **«Pegar texto» stays beside «Añadir un pasaje» in a kept trait of «Tu voz»,** though no board draws it: without it nothing can be pasted there.
- **In a work brought in from outside, `---` is still a change of scene.** The decision of 29 December is about what the author writes in Vivarium; a manuscript made in another program usually parts its scenes with it.
- **A remark of the second reading that proposes a change keeps the common card.** The quiet card of its board has no place for the proposal.
- **A card of the assistants is accepted whole or not at all.** When one of its changes no longer fits, none is written. «Deshacer», where the application can take back every change of the card, takes them all back. Only a change that fails while it is being written, with the disk full for example, stops the card there, and what was made before it stays.
- **«Eliminar» deletes a root even if another program has just changed it.** A version with that text is kept first.
- **The notices of the dictation show in focus mode too,** over the window. No board draws a place for them.
- **«Ver versiones» leaves focus mode,** because the versions need the room that mode hides.
- **Deleting a chapter leaves where they are the files that are not Vivarium's,** and the folder they stand in.
- **In «Borrados», a chapter is named without its episode,** as in 0.4.0. Its number is one in the whole work.
- **Where two boards disagree, the screen stays as it was.** It happens in the header of «Escuchar» and in the card of a contradiction.
