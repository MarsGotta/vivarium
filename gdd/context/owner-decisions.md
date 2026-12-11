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

## Story threads and the timeline

- **Open threads are a root type of the kit** (2026-12-11). The «Narrativa larga» kit gains **Hilo** (type id `Thread`): what the story opens and must close. Its fields are what it opens, where it is planted, how it should close and its state (abierto, cerrado or abandonado). It tracks return like Object, so the metrics say when a thread is planted and never named again. Creation, the navigator groups, the maps and the metrics take it like any other type, from the kit's data.
- **Events carry story time** (2026-12-11). An event's «Cuándo» is the author's own words («día 3 · noche», «otoño del año 2»). When the engine can read them (day, week, month, season and year numbers and ordinals, with the kit's vocabulary) the words place the event, and nothing is stored. When it cannot, the author arranges the event among the others and the engine writes the order in the event's front matter as `x-vivarium-story-order`. The words win once they read.
- **A «Cronología» view sits beside Mapa and Métricas** (2026-12-11), drawn in the canvas's visual language: the events in story order on one axis and the parts in the order they are told below it, with a line from each event to the parts that tell it, so flashbacks and jumps show. Threads appear as spans from where they were planted to where they close; an open one runs on, marked calmly. It filters by chapter like the maps. Arranging an event by dragging or with the keyboard writes its order through the store. No artboard draws it yet, so it is designed within the same system, light and dark.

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
