# Architecture

How Vivarium is put together, and why. Read it before you add, move or wire code. It describes the code as it is; the rules it must keep are in the [`vivarium-architecture` skill](../.agents/skills/vivarium-architecture/SKILL.md), and the reasons behind them are dated in the [product owner's decisions](../gdd/context/owner-decisions.md).

## The idea in four rules

Vivarium is one program whose parts are separated by what they know.

1. **Dependencies point inward.** The interface knows the app, the app knows the engine, the engine knows the core. Nothing inside knows what is outside it.
2. **The author's files are the only truth.** The index and every other cache can be deleted and made again from them.
3. **There is one write path.** Every file of the author's folder is written by one module, `store`.
4. **The AI stays outside.** Claude Code and Codex are separate programs. They read and propose through Vivarium's tools and never write a file.

The first two keep the product testable and the author free to leave. The last two protect the promise the product makes: the author's text changes only when they decide.

## The parts

```
ui/                 Angular, Kimen, TipTap          mobile/          Expo, React Native
  │ commands and events                               │ generated bindings (UniFFI)
src-tauri/          vivarium-app                    crates/mobile/   vivarium-mobile
  │                                                   │
  └────────────────── crates/engine/  vivarium-engine ┘
                        │  disk, git, SQLite, agents, sync, network
                      crates/core/    vivarium-core
                           rules over data in memory
```

| Part | What it knows | What it never does |
|---|---|---|
| `crates/core` | The rules: Markdown blocks, front matter, kits, numbering, mentions, scenes, norm checks, metrics, comment anchors, joins | Read or write anything, ask the time, start a thread |
| `crates/engine` | The author space on disk and everything around it: works, roots, versions, the copy in the cloud, the agents, the paired devices | Know that Tauri or a phone exists |
| `src-tauri` | macOS and the window: menus, Keychain, Trash, spelling, dictation, speech, PDF | Decide anything about the product |
| `ui` | What each screen shows and how it reacts | Read a file, build a path into the author's folder, talk to a model |
| `crates/mobile` | How to offer the engine to the phone and the tablet | Hold rules of its own |
| `mobile` | The screens of the iPhone and the iPad | The same as `ui` |

The phone is not a second implementation. It runs the same engine and the same core, and it reuses the plain TypeScript in `ui/src/rules` and `ui/src/copy` and the editor in `ui/src/editor`. What differs is described in [Mobile](mobile.md).

### The core

`crates/core` is made of functions over text and data. A date, a file's content or the list of a work's parts comes in as an argument, and the answer goes out as a value. That is why its tests need no folder and no clock. Two examples show the shape: `document.rs` cuts a Markdown file into blocks that keep their original bytes, and `kit.rs` reads a kind of writing from data.

### The engine

`crates/engine/src/lib.rs` is the whole public surface. One type, `Engine`, holds the state behind a lock and is cheap to clone; every capability is a method on it. The methods live in `crates/engine/src/engine/`, one file for each area, and the modules beside that folder hold what each area knows:

| Area | Modules |
|---|---|
| Works and their tree | `space`, `tree`, `species_kit`, `work_types`, `templates`, `views`, `outline_view` |
| Roots and what is known of them | `roots`, `property_views`, `knowers`, `who_knows`, `additions`, `discoveries` |
| The text and its states | `comments`, `scenes`, `publication`, `publish`, `deliveries`, `outputs`, `rewrites` |
| Notes, decisions, material | `notebook`, `decisions`, `material`, `canon` |
| Reading the whole work | `index`, `work_search`, `continuity`, `story_scenes`, `setups`, `functions` |
| Language and voice | `language`, `style`, `voice`, `listen`, `dictation` |
| The assistants | `ai`, `agent`, `proposed_changes`, `second_reading`, `presence`, `skills` |
| Other devices and copies | `hub`, `sync`, `github`, `mac_ai`, `mac_bring_in`, `store/cloud` |
| Bringing in a folder | `migration` |
| Writing | `store` |
| What goes wrong | `trouble_log` |

Modules follow knowledge and not the steps of the writing cycle. A module for each step (prepare, write, review, close) would need the same knowledge in all of them.

### The app

`src-tauri/src/main.rs` starts the engine, hands it the services only macOS can give (the Keychain, the Trash, the spelling checker, the cache folder), forwards its events to the window and registers the commands. The commands are in `src-tauri/src/commands/`, one file for each area. Each one calls one engine function away from the async threads and maps its error. If a command contains a decision about the product, the decision is in the wrong place.

The window has very few permissions. `src-tauri/capabilities/default.json` gives it its own events and dragging the title bar, the content security policy in `tauri.conf.json` allows no outside address, and pictures, sound and film arrive through a scheme of Vivarium's own, `vivarium-media:`, which serves only media files inside the open space.

### The interface

| Folder in `ui/src` | What it holds |
|---|---|
| `engine/` | The typed client, the only place that calls the engine, and `bindings.ts`, generated from Rust |
| `rules/` | Decisions of the interface as plain TypeScript, with nothing of Angular |
| `copy/` | Every text the author reads, in Spanish |
| `state/` | One store for each concern, with signals |
| `editor/` | TipTap: nodes, decorations and keys |
| `features/` | One folder for each screen or capability, entered only through its `index.ts` |
| `shared/` | Small pieces several features use |
| `styles/` | The tokens and the global styles |

There is no router: the app shows one of a few screens from what the engine says about the space and the work, and the open work keeps its own navigation. There is no state library either. Signals and one store for each concern have been enough.

## How the interface and the engine talk

The interface sends **commands** and receives **events**. A command asks for something and gets one answer. An event says that something changed: a version was recorded, a comment arrived, another program touched a file. The events are the variants of `EngineEvent` in `crates/engine/src/engine.rs`, and `main.rs` gives each one its name in the window.

**Types are written once, in Rust.** `ts-rs` generates `ui/src/engine/bindings.ts` from the engine's payloads, and the file is committed. After changing a payload, generate it again:

```sh
cargo run -p vivarium-app --example export_bindings
```

**Places in a text cross in one unit.** Rust counts UTF-8 bytes; JavaScript, macOS and the editor count UTF-16 units. `crates/core/src/offsets.rs` converts on one side and `ui/src/engine/offsets.ts` on the other. Nothing else converts.

**Errors cross in one shape.** An `ApiError` carries a stable code the interface switches on and an optional detail for the record. The words the author reads are in `ui/src/copy`, never in Rust.

## What happens when the author writes

This is the path that must not fail.

1. The author types in the editor. TipTap holds blocks, never Markdown.
2. Two seconds after the last key, or at once when they leave the part, the interface sends the blocks in order, each with its id (`ui/src/rules/autosave.ts`, `ui/src/rules/blocks.ts`).
3. The engine composes the file. The core compares each block with the one it read, writes only what changed and keeps the original bytes of the rest, front matter included. Edits that would silently drop a block the editor cannot model are refused.
4. `store` writes it. The new text goes to a scratch file beside the original and is flushed. Then the original is moved aside and read. Only if it holds what the edit was based on does the new text take its place. If it holds something else, another program changed it: it is put back, nothing is written, and the author is asked which one to keep.
5. If the app stops in the middle, opening the work puts the file back from the name it was moved to.
6. After five minutes without typing, what was saved is recorded as a version.

Two consequences are worth knowing before you touch this code. A disk that cannot exchange two files in one step gets no save at all, because the save could not be made safe. And a file with a syntax the editor cannot model is not damaged: the block it cannot model travels with its original bytes.

`store` writes every file of the author's folder. Two actions move a whole folder instead, and neither changes a file: taking the space out of iCloud, and sending a tree to the Mac's Trash. Two kinds of file are written outside `store` because they are not the author's: what the app keeps in its own data and cache folders, and the private files of an assistant's run.

## What happens when an assistant proposes

1. The author asks for something. The engine starts Claude Code or Codex as its own process, with no permission to write, and gives it an address where Vivarium answers with a set of tools.
2. The assistant reads the work through those tools and proposes through others. The engine treats everything that arrives as untrusted: it checks the shape, the ids and the quotes, and drops what does not fit.
3. A proposal is stored as data. The interface shows it as a card with the exact text.
4. The author accepts. Only then does the engine apply it, through the same `store` and over the bytes the card was made from. If the text has moved on, the card says so and nothing is written.

[Assistants](assistants.md) has the tools, the tasks and the limits.

## What runs at the same time

The engine has a few threads of its own, each with a name you can see in a debugger:

| Thread | What it does |
|---|---|
| `vivarium-watch` | Notices that another program changed the open part |
| `vivarium-texts` | The same for the other texts of the open work, and tells the author when they stop writing |
| `vivarium-versions` | Records a version after the pause |
| `vivarium-mention-rules` | Notices that a root's name or alias, or a source of the map, changed on disk |
| `vivarium-mcp` | Serves the tools to the assistants |
| `vivarium-chat-live`, `vivarium-queue` | A conversation that stays open, and the tasks that wait for their turn |
| `vivarium-cloud`, `vivarium-github` | The turns with the copy in the cloud, and the sign-in |
| `vivarium-hub` | Answers the paired devices |
| `vivarium-migration` | Converts a folder being brought in |
| `vivarium-record` | Writes the record of what goes wrong |

Outside changes are found by looking at the folder at short intervals and not by listening to macOS file events, which are advisory and arrive grouped. The engine's state is never held while git runs, so a version being recorded does not stop a save.

## What is kept, and what can be thrown away

| Where | What | If it is deleted |
|---|---|---|
| The author's folder | Their Markdown, and the plain files under `.vivarium/` that say what they decided | It is their work: git has the versions |
| `.vivarium/index.sqlite`, `.vivarium/cache/` | What is computed from the files | Made again |
| The app's own folders in the Mac's Library | The dictation model, the paired devices, which folder is the space, the record of what goes wrong | Downloaded, paired or chosen again |
| The Keychain | The key of the copy in the cloud | Connected again |

[File format](file-format.md) says what each file holds.

## The boundaries that are checked by a machine

A rule nobody checks is broken sooner or later. These are part of the `form` gate, described in [Development](development.md#the-gates):

- `cargo-deny` keeps Tauri, SQLite, git, the async runtime and the file watcher out of the core, and Tauri out of the engine (`gdd/checks/deny-core.toml`, `gdd/checks/deny-engine.toml`).
- `dependency-cruiser` keeps the file, shell and network plugins out of the interface, makes each feature be entered through its `index.ts`, and keeps Angular out of `rules/` and `copy/` (`gdd/checks/dependency-cruiser.cjs`).
- Clippy and `lizard` limit how long and how branched a function may be.

Three rules have no machine behind them, and a reviewer has to look: that the core does not reach for the standard library's file or clock functions, that nothing outside `store` writes in the author's folder, and that no word of a kind of writing (a chapter, a character) appears in the code outside a kit.

## Where does this go?

| You are writing | It goes in |
|---|---|
| A rule that decides something from data already in memory | `crates/core` |
| Something that touches the disk, git, SQLite, a process or the network | The engine module that owns that knowledge |
| Something only macOS can do | `src-tauri`, handed to the engine at startup if the engine needs it |
| A new command | Its area in `src-tauri/src/commands/`, one engine call |
| A decision of a screen | `ui/src/rules` |
| A text the author reads | `ui/src/copy` |
| A generic component that Kimen lacks | Kimen, not here |
| Something only one kind of writing needs | The kit's data in `crates/engine/kits/` |
| Something the phone needs too | The engine; then `crates/mobile` offers it |

## What was left out on purpose

There is no plugin system, no internal event bus, no dependency container in the engine and no layer to make it run on other desktops. Each was considered and left until something needs it. A kit already does what a plugin would: it adds a kind of writing without adding code.
