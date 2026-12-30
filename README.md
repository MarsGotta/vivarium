# Vivarium

Vivarium is a macOS app for writing long works alongside an AI editorial team. Your works stay as Markdown in your own folder, with git underneath. The AI reads, comments and proposes, and the text only changes when you accept.

## Install

```sh
brew install --cask marsgotta/tap/vivarium
```

It needs macOS 26 or later and a Mac with Apple silicon. The app is in Spanish. You can also download it from [Releases](https://github.com/MarsGotta/vivarium/releases): unzip it and move Vivarium to Applications.

To update it: `brew update && brew upgrade --cask vivarium`. The app never looks for updates by itself.

**How to use it:** the [user guide](docs/guide/getting-started.md) goes from the first launch to a published text.

**Status:** early. Keep a copy of your works, as you would with any new tool.

## What it does

- A minimal editor at the center, with mentions, local spelling, comments, versions and dictation on your Mac.
- The work's context (characters, places, relationships, secrets, references, or whatever a kind of writing needs) kept as linked notes in [OKF](https://github.com/open-knowledge-format/open-knowledge-format) that form a graph.
- Search in the whole work, and a notebook of decisions, revisions and notes.
- Templates for those notes, with properties you add, rename or invent, and values that can hold from one part on.
- A copy in the cloud, if you want one: private, in your own GitHub account or in another repository of yours, with every version.
- An AI that chats, comments inside the text, drafts on request and proposes changes, through your own Claude Code or Codex sign-in, and never writes your files. Everything else works without it.
- Deterministic checks without AI: spelling, typographic norms, craft metrics and project health.
- Calm by design: no streaks, goals or scores.

It comes with kits for long fiction, short prose, poetry and any other text. A kit is data, copied into each work, so its levels, their names and how the work comes out can be changed.

## Your works and your privacy

Everything is a plain file in the folder you choose, and stays readable without Vivarium. Nothing leaves your computer except what you start: the AI requests, which go through your own Claude Code or Codex, and the copy in the cloud, if you connect one. There is no Vivarium account and no telemetry. Vivarium never reads or keeps your Claude or Codex credentials, and the key of the copy stays in your Keychain.

An iPhone and iPad app lives in `mobile/` and syncs with your Mac over the local network, or through the copy in the cloud. It is not published yet.

## How it is built

- **Stack:** Tauri 2 with a Rust engine, an Angular UI built on [Kimen](https://kimen.dev) web components, and a TipTap editor.
- **Method:** [Gate-Driven Development](https://gate-driven.dev). The plan is in `gdd/`, the specification and its scenarios are in `gdd/context/`, and the exact visual design is in `design/`.
- **Documentation:** [`docs/`](docs/README.md) has the user guide, the [architecture](docs/architecture.md), the [file format](docs/file-format.md) and the rest.
- **To run it and change it:** [Development](docs/development.md). Run it on a copy of a fixture: without a folder, a development build opens the space you write in. See also [CONTRIBUTING.md](CONTRIBUTING.md).
- **For agents:** `AGENTS.md` maps the repository and the project skills in `.agents/skills/`. How a version is published is in [`release/`](release/README.md).

## License

[Apache License 2.0](LICENSE). What the app ships from others is in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), and the full texts are inside the app.
