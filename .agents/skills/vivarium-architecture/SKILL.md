---
name: vivarium-architecture
description: Use when adding, moving or wiring code in Vivarium (a crate, engine module, Tauri command or event, dependency or trait, or anything touching file writes, git, SQLite, the MCP server or the AI agents), or when unsure where code belongs. Covers where code goes, which way dependencies point, the single write path and what not to build.
---

# Vivarium architecture

Vivarium is a **modular monolith with an isolated core**: a Mac app and a phone app over one core and one engine, their parts separated by what they know rather than by technical layers. The aim is code that stays decoupled and easy to grow while staying simple (KISS, YAGNI). The product owner agreed these rules; the first four will also be rules in `gdd/constitution.md`, which every agent reads and every brief is checked against.

The gates are in `gdd/gates.yaml` and what they run is under `gdd/checks/`. How the parts work today, with the threads, the events and what each boundary check covers, is in `docs/architecture.md`; this skill holds the rules.

Read `vivarium-domain` with this skill for the vocabulary and the principles. `vivarium-engine` and `vivarium-ui` hold each side's own rules; `vivarium-testing` says how all of it is tested.

## The shape

```
ui/              TypeScript · Angular · Kimen web components · TipTap
                   shows and asks; never reads files, never talks to models
                     │  typed commands and events, generated from Rust types
src-tauri/       vivarium-app: Tauri wiring (commands, events, startup); no product logic
                     │
crates/engine/   vivarium-engine: capabilities, one module each, adapters at the edge
                     │   talks to disk and git, SQLite, Claude Code, Codex, the MCP server,
                     │   macOS voices, dictation, spellcheck
crates/core/     vivarium-core: pure rules; no I/O, no async, no Tauri

mobile/          the iPhone and iPad app (Expo) → crates/mobile (the bridge, no logic) → crates/engine
```

The engine's modules are listed in `crates/engine/src/lib.rs`. The ones to know first:

- `engine`: what the app calls, one file per capability, and the state of the open work;
- `space`: the author space and its settings; `kit` and `species_kit`: what each kind of writing brings;
- `tree`: branches and the work's documents;
- `roots`;
- `index`: graph, mentions, the project's health and every metric, craft included (metrics are queries to the index);
- `comments`: comments, threads and anchors;
- `language`: spelling and norm rules, chosen by the work's language, never by the kit;
- `ai`: agent runs, model per task, the MCP server; `agent`: what the team is told and remembers; `proposed_changes`: applying what the author accepts;
- `hub`, `sync` and `github`: the phone's channel, what travels, and the sign-in for the copy in the cloud;
- `trouble_log`: the record of what goes wrong;
- `voice`;
- `migration`: bringing in an existing folder;
- `store`: the single write path and versions;
- `dictation` and `listen`.

The core holds the rules that need no outside world: the data types, mention detection, "who knows what at this branch", norm rules, craft metrics, proposal diff and apply, comment anchor resolution, offset conversion, and the Markdown parser and deterministic formatter.

## The rules, and why

1. **Dependencies point inward: ui → app → engine → core.**
   - The core names nothing from an outer ring: no Tauri, SQLite, git, process or filesystem types, not even in error types. That keeps the rules testable in microseconds and lets the outer rings change without touching them.
   - A separate crate keeps Tauri, SQLite and git out only while the form gate's dependency ban holds. The standard library stays reachable, so the core also never uses `std::fs`, `std::process`, `std::net`, `std::env`, threads or the system clock; time comes in as a parameter. If the core seems to need I/O or async, the design is wrong.
   - `vivarium-engine` does not depend on `tauri` either. It reports events through one channel that `src-tauri` hands it at startup and forwards with `emit`, and it receives a main-thread executor the same way for the macOS APIs that need one. One channel to the app is not an event bus.

2. **Files are the only truth.** The author's Markdown files and the plain files under `.vivarium/` are what is real. The SQLite index is a cache that can be deleted and rebuilt at any time. Never store a fact only in the database, and never read a fact from it when deciding what to write. `vivarium-domain` lists the facts that are easy to put in the wrong place.

3. **One write path.** Every change to the author's folder goes through the `store`. The core applies the change and formats only the changed blocks. The `store` then checks that nothing changed outside, writes atomically, logs each decision and groups changes into versions. Author edits, accepted proposals, migrations and cycle closes all take this path. A second writer anywhere else breaks two principles: the author's text is never overwritten without acceptance, and the same content always produces the same bytes. `vivarium-engine` has the details.

4. **AI stays outside.** Claude Code and Codex are external processes. They get read access and the Vivarium MCP tools (read context, query the graph, submit proposals); they never write files. A proposal is data the engine stores; applying it is a core function that runs only when the author accepts. Everything an agent returns is untrusted input. `vivarium-engine` has the spawn and MCP rules.

5. **Modules follow knowledge, not the order of steps.** Split by what a module knows (roots, branches, comments, voice), never by the steps of the writing cycle (resume, prepare, write, review, check, close). A module per step leaks the same knowledge into every step; a module per piece of knowledge hides it in one place.

6. **Each module has a small public API and keeps the rest private.**
   - In Rust, a module's internals are private (`mod` without `pub`); only its entry items are `pub(crate)` or `pub`, and other modules call that entry only. The compiler enforces privacy, and `unreachable_pub` only keeps `pub` honest. Nothing checks yet that one module avoids another's `pub(crate)` items, so reviewers do.
   - In the UI, each feature folder exports only from its `index.ts`; the form gate enforces it.

## How the UI and the engine talk

- The UI sends **commands** (request → response) and listens to **events** (the engine announces changes: mentions recalculated, file changed outside, AI progress, proposal created). The table "How the interface connects to the engine" in `gdd/context/v1-spec.md` lists them per screen.
- **Commands are thin.** `src-tauri` validates and forwards to one engine function. If a command has an `if` about the product, that logic belongs in the engine or the core.
- **Types are written once in Rust and generated for TypeScript.** Never hand-write a duplicate on either side; a duplicate drifts silently.
  - The generator is `ts-rs`. After changing a payload, run `cargo run -p vivarium-app --example export_bindings`.
  - Payload types live in `src-tauri` or at the engine module's entry, not in the core; the core does not depend on the generator crate.
  - The generated file, `ui/src/engine/bindings.ts`, is committed. No gate notices a stale one: regenerate it yourself.
- **Offsets cross the boundary in one unit:** block id, start and end in UTF-16 code units of the block's plain text, the unit JavaScript strings use.
  - Rust works in UTF-8 bytes, and macOS spellcheck and speech in UTF-16; one core module converts between them.
  - The UI converts UTF-16 to ProseMirror positions in one helper, `ui/src/engine/offsets.ts`.
  - Both have tests over accents, ñ, em dashes, emoji and combining marks. Never convert ad hoc.

## Where does this go?

| You are writing… | It goes in… |
|---|---|
| A rule that decides something from data already in memory | `crates/core` |
| Something that reads or writes disk, git, SQLite, runs a process or talks to the OS | an engine module, at its edge |
| Orchestration of a user action across modules | the engine module that owns the action's knowledge |
| A Tauri command or event | `src-tauri`, calling one engine function |
| What a screen shows and how it reacts | `ui/src/features/<feature>/`, its state in `ui/src/state/`, its plain rules in `ui/src/rules/` |
| A generic visual component Kimen lacks | Kimen itself, not Vivarium (see `vivarium-ui`) |
| Something only one kind of writing needs (fiction, technical…) | the kit's data, not code (see `vivarium-domain`) |

## Abstractions: only at real seams

Add a trait when there is a real seam, not in case there might be one:

- **Two implementations exist now.** Claude Code and Codex behind one agent interface.
- **Something outside the process cannot run in tests:** macOS voices, dictation, the clock. The spellchecker is the system's, on the Mac and on the phone, so it has one too.

Use the real thing for everything else; `vivarium-testing` owns the rules on doubles.

## What we do not build (YAGNI)

- **No services, daemons or processes of our own** beyond those the product already needs: Claude Code, Codex, and whatever the MCP transport requires.
- **No plugin system.** A kit is data (a JSON file in `crates/engine/kits/`: levels, root types, review lenses, criteria), not code. A new kind of writing is a new file.
- **In the engine, no internal event bus, no dependency-injection container and no generic repository layer.** Plain function calls inside the engine; events only towards the UI.
- **macOS and iOS only.** The engine is shared by both, and an iOS app cannot start a process: nothing on the phone's path may run one.
- **No new crate** unless the compiler must guard a new boundary. Four are enough until one proves otherwise: core, engine, the app and the phone's bridge.
- **No configuration for something with one value.** Make it a constant until a second value is real.

When you are tempted to add any of these, say in your report, as a `decision:` line, which change needs it now. If none does, leave it out.

## Red flags to stop at

- `vivarium-core` gains `tokio`, `tauri`, `rusqlite`, `git2`, `notify` or anything that does I/O, or its code uses `std::fs`, `std::process`, `std::net`, `std::env` or the system clock.
- `vivarium-engine` gains `tauri`.
- A UI file imports `@tauri-apps/plugin-fs`, the shell or HTTP plugins, or builds a path into the author's folder.
- Code outside `store` writes, renames or removes anything in the author's folder, or runs git.
- An agent, a migration or a background task writes a file without going through a proposal or the write path.
- A module or function named after a cycle step (`review`, `check`, `prepare_*`, `close_*`) reaches into other modules' internals.
- A type is defined twice, once in Rust and once in TypeScript.
- A kit word (character, chapter, episode, secret, personaje, capítulo) appears in core, engine or `ui/` code or copy, outside data that came from the kit.
- A gate is silenced from product code: `#[allow]` or `#[expect]` on a denied lint, `eslint-disable`, `@ts-ignore`, `@ts-expect-error` or `@ts-nocheck`.
