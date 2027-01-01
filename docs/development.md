# Development

How to run Vivarium from the source, change it and prove the change. For where code goes, read [Architecture](architecture.md) first.

## What you need

A Mac with Apple silicon, macOS 26 or later, Xcode with its command line tools, Node and pnpm in the versions of `package.json`, and `rustup`, which takes the Rust version from `rust-toolchain.toml`. The gates also use Python 3.

The exact version of every library is in the lock files. This page does not repeat them, so that it cannot be wrong about them.

## Run it

```sh
pnpm install --frozen-lockfile
cp -R fixtures/tidewater-space ~/vivarium-try
export VIVARIUM_DEBUG_SPACE_SETTINGS=~/vivarium-try-settings.json
pnpm exec tauri dev -- -- ~/vivarium-try
```

The first build compiles the whole engine and takes a while. After that, a change in `ui/` shows at once and a change in Rust restarts the app.

**Always name a folder, and never your real one.** A development build has the same identity as the installed app. Started without a folder, it opens the space you write in, and it shares the installed app's Keychain entries, paired devices, dictation model and Trash. The variable above keeps the choice of folder apart; the ones [below](#settings-of-a-debug-build) keep apart the rest.

`fixtures/tidewater-space` is a small invented novel, enough for most work. `fixtures/mobile-space` has a serial and a collection of stories, and `fixtures/pan-de-casa-space` is a bread guide, which shows at once any place where the code assumed fiction.

To try the assistants for real, use the Settings window of that build. It starts your own Claude Code or Codex and spends your subscription.

### The phone and tablet app

It lives in `mobile/` and needs the bridge built first. The pieces it generates are not committed:

```sh
cargo build --locked -p vivarium-mobile --example editor_blocks
cd mobile && pnpm fixture && pnpm editor && cd ..
cd mobile/native && pnpm ubrn:ios && cd ../..
cd mobile && pnpm ios
```

[Mobile](mobile.md) explains what each piece is.

The bridge's TypeScript, generated into `mobile/native/` and not committed, grows old in a working copy without a word, and the phone's `tsc` then fails far from the cause. `sh gdd/checks/mobile.sh` makes it again every time; a `tsc` of your own does not, so after a change in Rust run `cd mobile/native && pnpm ubrn:ios` first.

## Change something

1. **Find what must be true.** The [specification](../gdd/context/v1-spec.md) describes each screen, the [scenarios](../gdd/context/v1-scenarios.md) say what must happen, and the [decisions](../gdd/context/owner-decisions.md) say what changed since and why. When two of them disagree, the latest decision wins.
2. **Put it where it belongs.** The table at the end of [Architecture](architecture.md#where-does-this-go) answers most doubts.
3. **Regenerate the types** if a payload changed: `cargo run -p vivarium-app --example export_bindings`.
4. **Think of the phone.** A capability of the engine is offered to it through `crates/mobile`. A text or a rule in `ui/src` may be used by both.
5. **Test it at the lowest level that can see it.**

Some rules are easy to break without noticing:

- Every text the author reads is in `ui/src/copy` or, when only the phone says it, in `mobile/src/copy`. The app speaks Spanish; the code, the documents and the commits are in English.
- Words of one kind of writing (chapter, character, secret) come from the kit. A journey runs the app on the bread guide and fails if it says episode, chapter, scene or character.
- An error the author can meet has a code in the engine and its words in the interface.
- A warning is not silenced from the code: no `#[allow]` on a lint the gate denies, no `eslint-disable`, no `@ts-ignore`.

## Tests

| What decides the outcome | Where the test goes | How it runs |
|---|---|---|
| A rule over data in memory | `crates/core`, beside the code or in `crates/core/tests` | `cargo test -p vivarium-core` |
| Disk, git, SQLite, agents, sync | Beside each module, and in `<domain>/api/tests` when it goes through the engine, with real temporary folders and repositories | `cargo test -p vivarium-engine` |
| A command, macOS, the window | `src-tauri` | `cargo test -p vivarium-app` |
| What the phone's bridge offers | `crates/mobile/tests` | `cargo test -p vivarium-mobile` |
| A decision of the interface | `tests/whole/journeys/*-rules.test.mjs`, which import `ui/src/rules` as it is | `node --test <file>` |
| What the author sees and what the file ends up holding | `tests/whole/journeys` | On the built app, see below |
| That a screen is as drawn | `tests/whole/design`, against `design/canvas` | On the built app |
| A screen of the phone | `mobile/__tests__` | `cd mobile && pnpm exec jest` |

Nothing is faked that can be real: files, git, SQLite and the tool server are the real ones, on a copy in a temporary folder. What cannot run in a test has a stand-in: Claude Code and Codex (`tests/whole/support/fake-claude.mjs`, `fake-codex.mjs`), GitHub (`fake-github.mjs`), the voices, the microphone, the Mac's spelling checker and the clock. No test reaches the network or a real model.

### On the built app

The journeys drive the real app through WebDriver. They need the judges' tools once, and a debug build for each change:

```sh
sh gdd/checks/install.sh
sh gdd/checks/build-debug.sh gdd/checks/tauri.gate.json
node --test --test-concurrency=1 tests/whole/journeys/autosave.test.mjs
```

The app opens outside every screen and does not take the keyboard, so you can go on working. Each launch has its own home folder, Trash and record, and ends with the run, even one you interrupt.

Some need more than a build:

- `quiet-window` asks macOS which window has the keyboard. The program that runs the tests needs the Accessibility permission, or two of its tests fail.
- `listen` watches the app for outgoing connections. Inside a network sandbox its last test fails.

### By hand, with the real assistants

`gdd/checks/agent-questions.mjs` and `gdd/checks/claude-live-smoke.mjs` run the installed Claude Code or Codex on invented stories and check the answers by code. They spend a subscription, so no gate runs them. A few Rust tests marked `#[ignore]` do the same for the command lines; each one says what it needs.

## The gates

A gate is a command that decides whether a change can go in. They are defined in [`gdd/gates.yaml`](../gdd/gates.yaml), with their configuration under `gdd/checks/`.

| Gate | What it proves | Command |
|---|---|---|
| `form` | Format, lints, the boundaries between the parts, licenses, size of functions, types and templates | `pnpm run lint` |
| `start` | The built app opens a folder and shows what is in it | In `gates.yaml` |
| `journeys` | The scenarios, on the built app | In `gates.yaml` |
| `design` | The screens, against the drawn ones | In `gates.yaml` |
| `mobile` | The bridge, its iOS code, the phone's types, lint and tests | `sh gdd/checks/mobile.sh` |
| `rust-tests` | The Rust tests, among them the ones that hold the order of the domains | `cargo test --workspace --locked --no-fail-fast` |
| `rules` | The tests that open no window: the rules and the layers of the interface and the phone, the words of the copy, the paths the pages name | `node ui/scripts/test.mjs` |
| `release` | Nothing meant for tests is in the app people install | `sh gdd/checks/release.sh` |
| `gitignore` | No build output is published and no source is left out | `sh gdd/checks/gitignore.sh gdd/checks/gitignore.rules` |
| `cfg-guard` | The judge behind `release` still works | In `gates.yaml` |

`seal`, `review` and `person-review` belong to the method and not to the code: the `gdd` skill runs them, and [`gdd/constitution.md`](../gdd/constitution.md) says when a change waits for the product owner.

One command runs what `rust-tests` and `rules` run, without a build of the app. Run it before you propose a change:

```sh
pnpm test
```

`ui/scripts/test.mjs` finds the tests of `tests/whole` that open no window. One of those, `tests/whole/journeys/paths-rules.test.mjs`, fails when a page, a comment or a test names a file of the repository that is not there.

There is no continuous integration. The gates run on the computer of whoever makes the change.

## Settings of a debug build

A debug build reads these variables. The installed app does not contain them: the `release` gate builds it and looks for their names inside.

| Variable | What it does |
|---|---|
| `VIVARIUM_DEBUG_SPACE_SETTINGS` | The file that remembers which folder is the space |
| `VIVARIUM_DEBUG_TRASH` | A folder that takes the place of the Trash. It must exist |
| `VIVARIUM_DEBUG_LOG_DIR` | Where the record of what goes wrong is written |
| `VIVARIUM_DEBUG_GITHUB`, `VIVARIUM_DEBUG_GITHUB_REPOS` | A GitHub of your own; keys then stay in memory and not in the Keychain |
| `VIVARIUM_DEBUG_NOW` | The date and time it is, such as `2026-12-09T22:30:00+01:00` |
| `VIVARIUM_DEBUG_APPEARANCE` | `light` or `dark`, whatever the Mac uses |
| `VIVARIUM_DEBUG_WINDOW` | `offscreen` opens the window where no screen shows it |
| `VIVARIUM_DEBUG_VERSION_PAUSE_MS` | The pause before a version is recorded |
| `VIVARIUM_DEBUG_SPELLING`, `VIVARIUM_DEBUG_DICTIONARY` | Fixed answers in place of the Mac's checker and dictionary |
| `VIVARIUM_DEBUG_LISTEN`, `VIVARIUM_DEBUG_DICTATION` | Stand-ins for the voices and the microphone |

There are a few more, for particular tests. `git grep VIVARIUM_DEBUG_` finds them all, and each one is explained where it is read.

## When something goes wrong

The installed app writes a record of failures, one file a day, in `~/Library/Logs/Vivarium`. It holds codes, numbers and ids, never a word the author wrote. `crates/engine/src/base/trouble_log` is the only code that writes it. A failure worth knowing about is noted there with a fixed word for the area and another for what happened.

A debug build writes it in the temporary folder, or where `VIVARIUM_DEBUG_LOG_DIR` says. One copy of the app runs for each folder of the record: a second one ends at once and leaves the first in front. To have two debug builds open, give each a `VIVARIUM_DEBUG_LOG_DIR` of its own.

## Propose the change

Changes go to `main` through pull requests, in English. Fixtures, examples and pictures use invented stories, never somebody's real work. How the project decides what to build and who approves it is in [`gdd/constitution.md`](../gdd/constitution.md).

Publishing a version is described in [`release/README.md`](../release/README.md).
