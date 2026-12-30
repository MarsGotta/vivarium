# The iPhone and iPad app

This page is for a developer who opens `mobile/` for the first time. It says what the app is, how it is put together, and how to build, run and test it.

The app is Vivarium for iPhone and iPad. It keeps its own copy of the works, and the author writes on it without the Mac. It is not published: it is built from source. How its text reaches other devices is in [sync and copies](sync-and-copies.md).

## How it is put together

| Layer | What it is | Where |
|---|---|---|
| Screens | Expo and React Native, with `@kimen/react-native` components | `mobile/src/` |
| Editor | A web page, inside a web view, that runs the same TipTap editor code as the Mac | `mobile/editor-web/`, `ui/src/editor/` |
| Bridge | The Rust engine, exported with UniFFI and turned into a React Native module | `crates/mobile/`, `mobile/native/` |
| Device functions | A small Swift Expo module: PDF text, clipboard, recording, on-device transcription, packing files | `mobile/modules/vivarium-device/` |

The phone uses the same `crates/core` and `crates/engine` as the Mac. The bridge names no path: the engine resolves every id against the author space and writes through its store. The phone cannot start processes, so it has no `git` command and no assistants of its own. Its versions use libgit2 (the `phone-git` feature). Spelling uses the iOS checker, `UITextChecker`.

The window's width decides the layout, not the device (`src/model/layout.ts`). A wide window gets a sidebar, and a narrow one gets tabs.

### One set of words

The Mac, the iPhone and the iPad share their wording and many of their rules. The app imports `ui/src/copy/` and `ui/src/rules/` through the `@ui/*` alias. For example, both decide when to save with `ui/src/rules/autosave.ts`. Words that exist only on the phone or tablet are in `mobile/src/model/` (`copy.ts` and the `*-copy.ts` files).

## The folders

| Folder | Holds |
|---|---|
| `src/app/` | The routes (`expo-router`). |
| `src/shell/` | The two layouts, with their bars. |
| `src/screens/`, `src/notes/`, `src/review/`, `src/search/`, `src/discoveries/`, `src/templates/`, `src/docs/`, `src/root/` | Screens and their parts. |
| `src/model/` | Logic with no React, and the phone's words. |
| `src/lib/` | Contexts, hooks and access to the device, such as the Keychain and Bonjour. |
| `src/editor/` | The web view and its side of the bridge to the editor page. |
| `src/theme/`, `src/ui/` | Tokens and shared pieces. |
| `src/e2e/` | Hooks for test and screenshot builds. |
| `editor-web/` | The editor page. |
| `native/` | The package `vivarium-bridge`, generated from `crates/mobile`. |
| `scripts/`, `plugins/` | Generators, and the Expo config plugin that adds the third-party notices. |
| `__tests__/`, `jest/` | Tests and their fakes. |

`app.json` is the Expo configuration. `app.config.js` adds to it.

## Setting it up

You need macOS with Xcode and the iOS SDK. The Node, pnpm and Rust versions are pinned in the root `package.json` and `rust-toolchain.toml`. See [development](development.md).

`mobile` and `mobile/native` are packages of the pnpm workspace. Install from the repository root. The editor bundle takes TipTap from `ui/`, so the whole workspace must be installed.

```sh
pnpm install --frozen-lockfile
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```

### Generate the pieces

Some files are generated and not committed. Make them before the first run, and again when their sources change.

| Command | Run in | Makes |
|---|---|---|
| `pnpm editor` | `mobile/` | The editor page as one HTML string in `src/generated/`, from `editor-web/` and `ui/src/editor/`. |
| `pnpm fixture` | `mobile/` | The invented sample space, packed into `src/generated/`. |
| `pnpm ubrn:ios` | `mobile/native/` | The bridge: Rust built for device and simulator, and its TypeScript bindings. |
| `pnpm tokens` | `mobile/` | `src/theme/vivarium-tokens.json`, from the design canvas. The result is committed. |

Run `pnpm ubrn:ios` again after a change to `crates/mobile`, `crates/engine` or `crates/core`, and `pnpm editor` after a change to the editor.

### Run it

In `mobile/`:

| Command | What it runs |
|---|---|
| `pnpm ios` | `expo run:ios`: builds the app and runs it. |
| `pnpm start` | `expo start`: the development server. |

The `mobile/ios` folder is generated and not committed. The app is native code, with the Rust bridge inside, so it needs its own build.

The repository has no script or signing settings for a physical device. Installing on one needs Xcode signing with an Apple account of your own.

### Test and screenshot builds

A normal build starts with an empty space. Two variables change that, and only test or screenshot builds set them.

| Variable | Effect |
|---|---|
| `EXPO_PUBLIC_E2E=1` | The first launch copies the sample space. The hooks in `src/e2e/` are active: they read a plan from `e2e.json` in the app's documents and write proof files there. |
| `EXPO_PUBLIC_E2E_ORIENTATION=landscape` or `portrait` | With the first one, holds the window in that orientation. |

The sample space is made from `fixtures/mobile-space/`, with the invented story *Tidewater*.

`crates/mobile/examples/` has stand-ins for the Mac. `mac_double` runs the engine's hub on a copy of an invented space, so a simulator can pair and sync with no Mac app.

## Tests

| What | Command |
|---|---|
| Types | `pnpm exec tsc --noEmit` in `mobile/` |
| App and editor tests | `pnpm test` in `mobile/` |
| Bridge tests | `cargo test --locked -p vivarium-mobile` |
| Everything the gate runs | `sh gdd/checks/mobile.sh` |

Jest has two projects (`jest.config.js`): `app`, for React Native, and `editor`, for the editor page in jsdom. The editor tests compare with the engine's Markdown blocks through an example program. Build it first with `cargo build --locked -p vivarium-mobile --example editor_blocks`.

`gdd/checks/mobile.sh` runs after `gdd/checks/install.sh`. It adds the targets, tests and lints the bridge, generates the pieces, type-checks and runs Jest.

## On the device

The author space is the folder «Espacio de autoría» in the app's documents. The Files app shows it («Todo vive en este iPhone, en Archivos › Vivarium.», "Everything lives on this iPhone, in Files › Vivarium"). A first launch holds only the space's marker.

State that belongs to this device alone is kept outside the documents, under `Library/Application Support/device`. It does not travel and does not show in Files. Keys are in the Keychain.

## What the phone does alone, and what needs the Mac

| On its own | Needs the Mac |
|---|---|
| Reading and writing, versions, search, spelling | Claude and Codex: chat, drafts, readings, preparing a close |
| Making a tree by hand | Accepting what the assistants proposed in a chat |
| Deciding on a review card; the next sync carries the decision to the Mac | Bringing files or a folder into the space |
| The copy in the cloud, including bringing a space | Moving a tree to the Trash |

A request to the assistants made while the Mac is away waits in a queue. See [requests to the assistants](sync-and-copies.md#requests-to-the-assistants).

## How it differs from the Mac app

- The layout follows the window's width, with tabs when it is narrow.
- There is no Trash: the app never removes a tree itself.
- A new or changed file made by another app while Vivarium was closed is not reported when a work opens, as it is on the Mac.
- Dictation is the system's own, on the device.
- The bridge is a small API over the engine, so a feature of the Mac app appears on the phone only when the bridge exports it and a screen uses it.
