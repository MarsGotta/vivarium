# Constitution

What every agent needs at every gate and can't work out from the product itself. It goes into every call, so keep it short. A rule that matters in only one zone goes to that zone's context in the blueprint.

When the person leaves a choice to the orchestrator, find their words and the scope in [the project decisions](decisions.md), if present.

## The product

Vivarium is a macOS desktop app for writing alongside an AI editorial team, with the works kept as Markdown on the author's own computer. The full v1 specification is `gdd/context/v1-spec.md`, its scenarios are in `gdd/context/v1-scenarios.md`, and later decisions are in `gdd/context/owner-decisions.md`.

- **Who it is for (seen):** one author who writes serialized fiction in Spanish and publishes it in installments on Wattpad. Beyond v1, any author of any kind of document or editorial project.
- **What happens to them today (seen; the cost is assumed):** the bible, the manuscript and the AI help live in separate tools, a cloud docs editor and Claude Code. Nothing checks consistency deterministically, the AI's suggestions are not tied to the text, and the author carries the context from one tool to the other.
- **What the first version achieves (seen):** the author keeps writing their serialized novel inside Vivarium, with everything they use today, without going back to the cloud docs editor or Claude Code. It covers the full cycle of one part, from resuming to closing, with the minimum in each piece. Waiting:
  - publishing from the app;
  - the other kits (poetry, short story, technical writing);
  - accounts, sync and collaboration;
  - mobile and web.
- **How we'll know it serves (assumed):** the author writes, checks and publishes whole parts inside Vivarium and closes their cycles there. We stop and rethink if they go back to the old tools for something v1 should cover, or if a single word of their text is lost or changed without their acceptance.
- **The biggest doubt (seen in research):** whether the editor can keep the author's Markdown byte-stable, since TipTap's Markdown support is not. A second doubt is whether Anthropic's terms allow a local open-source app to drive the author's own Claude Code subscription. Either one turning out wrong would change the plan.

## How to work on the product

The product has no code yet. The first change that ships code adds these commands as written; the gates call the tools directly with their configs under `gdd/checks/`. The tools, versions and sources are in `gdd/recipes/desktop-tauri.md`.

| What | Tools and versions | Local command or steps | CI command or steps |
|---|---|---|---|
| Install | Rust 1.100.1 (`rust-toolchain.toml`), Node 26.14.0, pnpm 12.26.0 | `pnpm install --frozen-lockfile && cargo fetch --locked` | Same, on `macos-latest`, after installing Node and pnpm |
| Build | Tauri 2.13, Angular 22.3 (`ui/`) | `pnpm exec tauri build` (runs `ng build` first) | `pnpm exec tauri build --debug --no-bundle` for the gates |
| Check | cargo-nextest, Clippy, rustfmt, cargo-deny; `ngc`, ESLint with angular-eslint, dependency-cruiser, Vitest, `ng test` | The gate commands in `gdd/gates.yaml` | The same commands |
| Use it | Tauri | `pnpm exec tauri dev` | Not in CI; a release is a macOS build installed by the author |

## How a change ships

A change goes into `main` through the layer, by a local merge, once its gates and its review pass (`gdd ship <id> --merge`). The repository will be public: commits and pull requests are in English, and no commit or pull request credits an AI assistant. The author puts a version in use by building the app from `main` and installing it; `gdd release` records it.

## Rules that hold everywhere

- **The author's text is never overwritten.** The AI proposes, and prose changes only when the author accepts a proposal or asks for the fix.
- **Every fact has one source.** The author's Markdown files are the only truth. Anything under `.vivarium/` that can be rebuilt, such as the SQLite index, is a cache.
- **Everything belongs to the author.** Their folder holds plain Markdown with git underneath, and nothing ties them to Vivarium. Nothing leaves their computer except the AI calls they start, and Vivarium never reads or stores their Claude credentials.
- **Calm comes first, and what needs no judgment is not done by a model.** There are no word counters, streaks, goals, scores or pressuring notices. The graph, mentions, spelling, norm rules, metrics and project health are deterministic code.
- **Vivarium is for any kind of document.** Nothing in the code assumes fiction. What a kind of writing needs comes from its kit, as data.
- **Dependencies point inward, and there is one write path.** The order is ui → app (Tauri) → engine → core, and the core is pure Rust with no I/O. Every write to the author's folder goes through the engine's `store`.
- **AI agents stay outside.** Claude Code and Codex read and propose through Vivarium's MCP tools and never write files. Their output is untrusted input.
