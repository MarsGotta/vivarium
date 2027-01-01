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
| `crates/engine` | The author space on disk and everything around it: works, roots, versions, the copy in the cloud, the agents, the paired devices | Know that Tauri exists |
| `src-tauri` | macOS and the window: menus, Keychain, Trash, spelling, dictation, speech, PDF | Decide anything about the product |
| `ui` | What each screen shows and how it reacts | Read a file, build a path into the author's folder, talk to a model |
| `crates/mobile` | How to offer the engine to the phone and the tablet | Hold rules of its own |
| `mobile` | The screens of the iPhone and the iPad | The same as `ui` |

The phone is not a second implementation. It runs the same engine and the same core, and it reuses the plain TypeScript in `ui/src/rules` and `ui/src/copy`, the editor in `ui/src/editor` and the plain files of `ui/src/engine` (the types, the errors, the offsets). `tests/whole/journeys/phone-layers-rules.test.mjs` fails when it takes anything else, or when an import of Angular or Tauri comes under what it takes. What differs is described in [Mobile](mobile.md).

### The core

`crates/core` is made of functions over text and data. A date, a file's content or the list of a work's parts comes in as an argument, and the answer goes out as a value. That is why its tests need no folder and no clock. Two examples show the shape: `text/document.rs` cuts a Markdown file into blocks that keep their original bytes, and `kit.rs` reads a kind of writing from data.

It is a folder for each subject, and each knows only the ones before it: `base` (lines, letters, days), `front` (the header of a file), `kit`, `tree`, `text`, `join`, `roots`, `notebook`, `canon`, `language`, `voice`, `publishing`, `story`, `documents`, `bring_in` and `changes`. `lib.rs` lends the rest of the app what each subject offers, in that order.

### The engine

`crates/engine/src/lib.rs` is the whole public surface. One type, `Engine`, holds the state behind a lock and is cheap to clone; every capability is a method on it.

The engine is a folder for each **domain**, a part of the product that has its own knowledge. In a domain, `<domain>.rs` and the files beside its `api` hold what it knows, as functions that receive what they need. `<domain>/api` holds the methods of `Engine` that answer for it: each one takes the lock, asks those functions and gives back the answer. Only the `api` folders touch the engine's state, which is declared in `crates/engine/src/engine.rs`.

Whoever changes a work holds two things while it does: the engine's state, and the files of the work, which another copy of Vivarium could be writing. `Engine::hold` takes both in that order and lets go of both at once. Two commands that took them the other way round would wait for each other for ever, so in every test the state refuses a thread that already holds the files of a work.

The domains stand in one order. What a domain knows may use the ones above it in this table and none of the ones below. Its `api`, which answers for the whole app, may ask any of them:

| Domain | What it knows |
|---|---|
| `base` | Errors, the record of what goes wrong, who writes, locks, the names of files |
| `store` | The one way into the author's folder: files, versions, git, the cache and where each thing is kept |
| `kit` | What a kind of writing brings, as data |
| `tree` | The works, their branches and their levels |
| `text` | What is known of blocks of text and scenes without a work around them |
| `roots` | The roots, their properties, their links and their templates |
| `writing` | A part: its text, its comments, its scenes, its pictures and what other programs change |
| `notebook` | The Cuaderno: notes, entries and the decisions of the plot |
| `material` | The Material and the canon |
| `language` | Spelling, the norm, reading aloud and dictation |
| `voice` | The author's voice, preferences and style |
| `publishing` | What goes out, when and as what files |
| `documents` | The documents of the space and of a work, and the view each one has |
| `story` | What the whole work holds: the index, the maps, the chronology, the discoveries and the metrics |
| `team` | The assistants: their runs, the chat, the readings, their memory and what they propose |
| `search` | The search in the whole work |
| `library` | The author space: its works, its settings and how it looks |
| `bring_in` | Bringing in a folder the author already has |
| `cloud` | The copy in the cloud |
| `phone` | The paired phone and tablet, from both sides |

Domains follow knowledge and not the steps of the writing cycle. A domain for each step (prepare, write, review, close) would need the same knowledge in all of them.

The app and the interface use the same names: `src-tauri/src/commands/roots.rs`, `ui/src/engine/client/roots.ts`, `ui/src/rules/roots`, `ui/src/state/roots` and `ui/src/features/roots` are the same domain seen from each side. The interface has four more, for what only a screen has: `outside` (the notices of what another program changed), `review` (the comments and the closing of a part), `settings` (the window of Ajustes) and `shell` (the main window, its bars and its panels).

### The app

`src-tauri/src/main.rs` starts the engine, hands it the services only macOS can give (the Keychain, the Trash, the spelling checker, the cache folder), and registers the commands. What asks macOS for those, opens an address or a folder, or reads the Mac's name is in `src-tauri/src/mac/`. `events.rs` takes to the windows what the engine says. The commands are in `src-tauri/src/commands/`, one file for each domain of the engine. Each one calls one engine function away from the async threads and maps its error. If a command contains a decision about the product, the decision is in the wrong place.

The window has very few permissions. `src-tauri/capabilities/default.json` gives it its own events, the scale of its screen, whether it fills it, being moved by the title bar and, in a debug build, the inspector (⌥⌘I); the content security policy in `tauri.conf.json` allows no outside address, and pictures, sound and film arrive through a scheme of Vivarium's own, `vivarium-media:`, which serves only media files inside the open space.

Closing waits for the page, because what the author typed in the last two seconds is only there. `closing.rs` holds the red button, and also Command-Q, the Dock and a log-out, which on the Mac reach the app without passing through Tauri. It asks the main window, which saves and answers that the app may close or that something keeps it open. What keeps it open is a question on the page: which of two versions of a text to keep, or whether to close without a form half filled in or a text that could not be saved. After ten seconds without an answer the author is asked whether to go on waiting, so the app can always be closed.

### The interface

| Folder in `ui/src` | What it holds |
|---|---|
| `engine/` | The typed client, the only place that calls the engine, with a file for each domain in `client/`, and `bindings.ts`, generated from Rust |
| `rules/` | Decisions of the interface as plain TypeScript, with nothing of Angular. A folder for each domain, and at the top what any of them may use |
| `copy/` | Every text the author reads, in Spanish |
| `state/` | One store for each concern, with signals. A folder for each domain |
| `editor/` | TipTap: nodes, decorations and keys |
| `features/` | The screens. A folder for each domain, entered only through its `index.ts` |
| `shared/` | Small pieces several domains draw with. They know no store |
| `styles/` | The tokens and the global styles |

A layer looks only inwards: `features` at `state`, `editor` and `shared`; all of them at `rules`, `copy` and `engine`; and `rules` only at `copy` and at the types of the engine.

A screen may read from the engine what only it shows. Whatever writes goes through the store of its domain, never from a screen or a shared piece: the store saves what still waits, passes the revision the change is based on and takes the new one. Which commands only read, and which an assistant may propose, is said by the app, in the test of its commands (`src-tauri/src/commands/proposable.rs`), and `tests/whole/journeys/stores-rules.test.mjs` reads it from there and fails when a file of `features/` or `shared/` asks for another one.

There is no router: the app shows one of a few screens from what the engine says about the space and the work, and the open work keeps its own navigation. There is no state library either. Signals and one store for each concern have been enough.

## How the interface and the engine talk

The interface sends **commands** and receives **events**. A command asks for something and gets one answer. An event says that something changed: a version was recorded, a comment arrived, another program touched a file. Each domain of the engine declares what it says in its `event.rs`. `EngineEvent` holds them together, and `src-tauri/src/events.rs` gives each one its name in the window.

**Types are written once, in Rust.** `ts-rs` generates `ui/src/engine/bindings.ts` from the engine's payloads, and the file is committed. After changing a payload, generate it again:

```sh
cargo run -p vivarium-app --example export_bindings
```

A test of the app (`src-tauri/tests/bindings.rs`) fails while the committed file is not what the engine says.

**Places in a text cross in one unit.** Rust counts UTF-8 bytes; JavaScript, macOS and the editor count UTF-16 units. `crates/core/src/base/offsets.rs` converts on one side and `ui/src/engine/offsets.ts` on the other.

**Errors cross in one shape.** An `ApiError` carries a stable code the interface switches on and an optional detail for the record. The words the author reads are in `ui/src/copy`, never in Rust.

What the engine itself puts in the author's folder or in her history is data, and stays in Rust: the names of the versions are all in `crates/engine/src/store/version_names.rs`, and Vivarium reads her history back by those words. The engine also says what a branch with no type is called, «texto» or «grupo» (`tree/node.rs`), because the name goes into versions as well as onto the screen. So are the headings it writes into her files and reads back (the questions of the Zeed where a kit names none, «Sin clasificar», the outline's «Cuándo.» where the kit names no other word) and what it puts into a book she exports («Índice», «De dónde sale cada cita»). Some words that are only shown are still written in Rust: what a document that is no branch is called (`writing/part.rs`: «documento», «Notas de …»), the blank root and the hint of a renamed template (`kit/templates.rs`), «aprobado» in the outline of a work that comes out together, and the rows of a bring-in plan. The menus of the Mac are built in Rust, in `src-tauri`, and are not in `ui/src/copy` either.

## What happens when the author writes

This is the path that must not fail.

1. The author types in the editor. TipTap holds blocks, never Markdown.
2. Two seconds after the last key, or at once when they leave the part, the interface sends the blocks in order, each with its id (`ui/src/rules/writing/autosave.ts`, `ui/src/rules/writing/blocks.ts`).
3. The engine composes the file. The core compares each block with the one it read, writes only what changed and keeps the original bytes of the rest, front matter included. Edits that would silently drop a block the editor cannot model are refused. Nothing a block says refuses a save: what Markdown cannot write as the editor holds it is written in the nearest way it can, with every word.
4. `store` writes it. The new text goes to a scratch file beside the original and is flushed. Then the original is moved aside and read. Only if it holds what the edit was based on does the new text take its place. If it holds something else, another program changed it: it is put back, nothing is written, and the author is asked which one to keep.
5. If the app stops in the middle, opening the space puts the file back from the name it was moved to.
6. After five minutes without typing, what was saved is recorded as a version. With the author away, the engine then packs what git keeps loose, once that is about a thousand objects: it takes nothing out of the history.

**The text stays open whatever happens around it.** The engine keeps the open text in one place, `open_part`: its blocks, its bytes and the place of its file change together or not at all. A change in the text itself, such as a save, a scene or a block that moves, goes through the operations of that module. Any other write that can touch its file or move it, such as a change of the tree, the outline, the levels or the deliveries, or an accepted card, goes through `crates/engine/src/writing/api/open_files.rs`, which takes the open text along. The next save then starts from what the file says now. When the change ends, the interface asks for the text with `open_text` and shows it where it is, with the caret and the undo it had. A new action that writes in the author's files goes through one of those two doors. If it does not, the next words cannot be saved.

Two consequences are worth knowing before you touch this code. A disk that cannot exchange two files in one step gets no save at all, because the save could not be made safe. And a file with a syntax the editor cannot model is not damaged: the block it cannot model travels with its original bytes.

`store` writes every file of the author's folder. Two actions move a whole folder instead, and neither changes a file: taking the space out of iCloud, and sending a tree to the Mac's Trash. Some files are written outside `store` because they are not the author's: what the app keeps in its own data and cache folders, the private files of an assistant's run, and what the copy in the cloud keeps for itself under `.git`.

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
| `vivarium-mention-rules` | Notices that a root's name or alias, or a source of the map, changed on disk, and that anything the health, the metrics and the story's checks are read from did, so that no screen asks on a timer |
| `vivarium-mcp` | Serves the tools to the assistants |
| `vivarium-review`, `vivarium-chat`, `vivarium-draft`, `vivarium-close`, `vivarium-propagate`, `vivarium-canon`, `vivarium-presence`, `vivarium-view-marks`, `vivarium-lessons` | The run of an assistant while it lasts, one at a time |
| `vivarium-chat-live`, `vivarium-queue` | A conversation that stays open, and the tasks that wait for their turn |
| `vivarium-cloud`, `vivarium-github` | The turns with the copy in the cloud, and the sign-in |
| `vivarium-hub`, `vivarium-phone-run`, `vivarium-phone-proposal` | Answers the paired devices, and runs what one of them asks of the assistants |
| `vivarium-migration` | Converts a folder being brought in, and is also the run that proposes where its files go |
| `vivarium-record` | Writes the record of what goes wrong |

Outside changes are found by looking at the folder at short intervals and not by listening to macOS file events, which are advisory and arrive grouped. The engine's state is not held while git records what the author does as she writes, nor while the library's screen asks for its trees, which it does every moment, nor while a run that was stopped ends its program and checks the files for the last time, so neither keeps a save or another command waiting. Choosing a space, opening a tree, bringing in a folder and answering about a tree the copy took away still ask git with the state held.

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
- `dependency-cruiser` keeps the file, shell and network plugins out of the interface, makes each feature be entered through its `index.ts`, and keeps Angular out of `rules/`, `copy/` and `editor/` (`gdd/checks/dependency-cruiser.cjs`).
- Clippy and `lizard` limit how long and how branched a function may be.

Others are tests, which read the code instead of running it, because no compiler asks what they ask. The gates `rust-tests` and `rules` run them:

- `crates/engine/tests/architecture/` fails when what a domain of the engine knows names a domain that comes after it, when it reaches for the engine's state, when anything but `store` writes, moves or deletes a file, and when a record under `.vivarium/` is neither listed in `store/branch_records.rs` as hanging from a branch nor said in the test not to. The few files that write things that are not the author's are listed there with the reason.
- `crates/core/tests/purity.rs` fails when the core reaches for files, the clock, threads, processes or the network of the standard library, and when a subject of the core names one that comes after it, or takes a name without saying its subject.
- `tests/whole/journeys/layers-rules.test.mjs` fails when a layer of the interface looks outwards or two domains of one layer need each other. `phone-layers-rules.test.mjs`, beside it, does the same with the folders of the phone.
- `tests/whole/journeys/tokens-rules.test.mjs` fails when a style names a token of Vivarium that nothing sets, or a name of Kimen that Kimen does not have: CSS says nothing about either.
- `tests/whole/journeys/events-rules.test.mjs` fails when the engine says something nobody listens to, or when the interface listens to something nobody says.
- `tests/whole/journeys/fixed-words.test.mjs` fails when a text of the app names a kind of writing (a chapter, a character) by itself instead of taking the work's words.
- `crates/engine/tests/architecture/kit_words.rs` counts, domain by domain, how often the Rust code and its strings still say chapter, character, episode, secret, capítulo or personaje outside a kit. No domain may say them more often than it did. The rule is still far from true: much of what a story holds, of bringing a folder in and of the assistants' tasks was written for a novel.

What still breaks one of these rules is named in the test itself, in a list that may only get shorter.

## Where does this go?

| You are writing | It goes in |
|---|---|
| A rule that decides something from data already in memory | `crates/core` |
| Something that touches the disk, git, SQLite, a process or the network | The domain of the engine that owns that knowledge, beside its `api` |
| A new thing the engine can be asked | A method in the `api` of its domain, which takes the lock and asks what the domain knows |
| Something only macOS can do | `src-tauri`, handed to the engine at startup if the engine needs it |
| A new command | The file of its domain in `src-tauri/src/commands/`, one engine call, and its client in `ui/src/engine/client/` |
| A decision of a screen | The folder of its domain in `ui/src/rules` |
| A text the author reads | `ui/src/copy` |
| A generic component that Kimen lacks | Kimen, not here |
| Something only one kind of writing needs | The kit's data in `crates/engine/kits/` |
| Something the phone needs too | The engine; then `crates/mobile` offers it |

## What was left out on purpose

There is no plugin system, no internal event bus, no dependency container in the engine and no layer to make it run on other desktops. Each was considered and left until something needs it. A kit already does what a plugin would: it adds a kind of writing without adding code.
