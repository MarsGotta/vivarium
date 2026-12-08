# Vivarium

Vivarium is a macOS desktop app for writing alongside an AI editorial team. Your works stay as Markdown in your own folder, with git underneath. The AI reads, comments and proposes, and the text only changes when you accept.

**Status:** early. The product is specified and the development plan is in place; there is no code yet.

## What it will do

- A minimal editor at the center, with mentions, local spelling, comments and versions.
- The work's context (characters, places, relationships, secrets, references, or whatever a kind of writing needs) kept as linked notes in [OKF](https://github.com/open-knowledge-format/open-knowledge-format) that form a graph.
- An AI that chats, comments inside the text and drafts on request, through your own Claude Code or Codex sign-in, and never writes your files without your acceptance.
- Deterministic checks without AI: spelling, typographic norms, craft metrics and project health.
- Calm by design: no word counters, streaks or goals.

The first version targets long-form fiction written in Spanish. The architecture is general, so other kinds of writing come as new kits.

## How it is built

- **Stack:** Tauri 2 with a Rust engine, an Angular UI built on [Kimen](https://kimen.dev) web components, and a TipTap editor.
- **Method:** [Gate-Driven Development](https://gate-driven.dev). The plan is in `gdd/`, the specification and its scenarios are in `gdd/context/`, and the exact visual design is in `design/`.
- **For contributors and agents:** `AGENTS.md` maps the repository and the project skills in `.agents/skills/`.

## License

[Apache License 2.0](LICENSE).
