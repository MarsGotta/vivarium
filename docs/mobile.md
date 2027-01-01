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

The window's width decides the layout, not the device (`src/platform/layout.ts`). A wide window gets a sidebar, and a narrow one gets tabs. Both are one shell, which stays mounted with the writing screen in it for as long as the app lives. A screen that covers it, as «Añadir árbol» does, goes back to it with `back` or `dismissTo`: `navigate` would put a second shell on top.

### One set of words

The Mac, the iPhone and the iPad share their wording and many of their rules. The app imports `ui/src/copy/` and `ui/src/rules/` through the `@ui/*` alias. For example, both decide when to save with `ui/src/rules/writing/autosave.ts`. Words that exist only on the phone or tablet are in `mobile/src/copy/`. What a work calls its own things (its texts, its scenes, its canon) is said there as on the Mac, with `say` in a getter: the words are the open work's each time the sentence is read. `__tests__/own-words.test.ts` reads the sources and names any sentence that says «parte» or «episodio» by itself.

### How a part is saved

`src/features/writing/part-session.ts` keeps the part that is open and `src/features/writing/saver.ts` saves it: two seconds after the last key, and at once when the author leaves the part or the app. A save that the folder did not take is tried again every five seconds, and the screen says so with a button to try at once. A part that turns out to be locked is not tried again: the screen offers «Editar igualmente».

The engine writes only the part it holds open. A change of the tree can make it let the part go, and a sync can take the part to another place. Before each save, and each time the works are read again, the screen looks at which part the engine holds, and goes with it or opens it again. The engine may then have other names for the blocks: the page takes them and keeps its text, the caret and what can be undone. A file that says something else by then is never written over: the author is asked which text to keep.

What the file does not have yet is also held on the device (`src/space/held-words.ts`): when a save does not go through, when the app leaves the screen, and every five seconds while the author types without a rest. She leaves a part only once every word is in the file or on the device, and «Atrás» does not take her away from a question between two texts. Whichever she chooses, the other one is in a version: hers goes into one as soon as she is asked, as on the Mac, and again with what she writes before she goes on with the other text, and that one goes into a version before hers is saved over it. Where no version of hers can be made, the question does not say that both are kept. If iOS ends the page or the app, the part comes back with those words and they are saved as if typed again. Any other screen says which text is waiting, in a notice over its foot that opens it: the words of a part, the text of a root, a text of her voice (`src/space/held-voice.ts`, held when it cannot be written and in its field again when she comes back), and a note whose file another program changed, which waits for her to choose. The text of a root that is no longer there has no page, and neither have the words for a trait of her voice that another device renamed or removed: the notice shows them, to be copied or let go. What waits for a part or for a root goes with it when a sync or the copy in the cloud takes it to another place, also when what changed is the name of its tree's folder. The engine tells those moves apart from the notice of what arrived (`take_moved`), so a move she asked for is followed too.

When the app leaves the screen, `src/space/leaving.ts` has every place that holds words save them: the part, the notes and the text of a root. Then it records one version and sends it to the copy in the cloud. iOS gives a few seconds in all, so it waits for the saves two at most.

### When a screen reads again

The screens stay mounted, and read the engine through `useRead` (`src/space/use-read.ts`) and `useEngine` (`src/space/use-fresh.ts`). What they read is read again after a change of hers, when something came from the Mac or from the copy in the cloud, on a new day and when the app comes to the front: at once in the screen in front, and in the others as she comes back to them. The tree of each work, and where she stands in it, are read by work (`src/space/reading.ts`), so a change in one of them does not read the others. A save of the editor waits for the next change of screen, so that nothing is read while she types.

## The folders

| Folder | Holds |
|---|---|
| `src/app/` | The routes (`expo-router`). |
| `src/shell/` | The bars that draw the domains: the iPad's sidebar and bar, the iPhone's tabs, and the pushed page under that bar. |
| `src/features/<domain>/` | The screens of a domain, what they show and what they remember: `writing`, `review`, `roots`, `story`, `cloud`… The names are those of the Mac's interface and of the engine. What a screen shows, without React, is in the file named after it that ends in `-model.ts`, or in one with a name of its own. |
| `src/space/` | The space open on this device and the tree the author is in, and how a screen reads them. |
| `src/platform/` | The device: its files, its keyboard, the clocks of the waits, the record of errors. |
| `src/editor/` | The web view and its side of the bridge to the editor page. |
| `src/copy/` | The words that only the phone and the tablet say. |
| `src/theme/`, `src/ui/` | Tokens and shared pieces, among them the frames of a screen of the iPhone and of the iPad. |
| `src/e2e/` | Hooks for test and screenshot builds. |
| `editor-web/` | The editor page. |
| `native/` | The package `vivarium-bridge`, generated from `crates/mobile`. |
| `scripts/`, `plugins/` | Generators, and the Expo config plugin that adds the third-party notices. |
| `__tests__/`, `jest/` | Tests and their fakes. |

The folders look one way: what is shared (`theme`, `copy`, `platform`, `ui`, `space`, `editor`) knows no domain, and two domains do not need each other. `tests/whole/journeys/phone-layers-rules.test.mjs` holds it. A frame takes what another domain draws from whoever puts the screen together: the route hands the search the project's health, and the shell hands the sidebar the row of the copy in the cloud.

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
| The rules of React's hooks | `pnpm lint` in `mobile/` |
| App and editor tests | `pnpm test` in `mobile/` |
| Bridge tests | `cargo test --locked -p vivarium-mobile` |
| Everything the gate runs | `sh gdd/checks/mobile.sh` |

The bridge's answers that Jest reads are kept in `mobile/__tests__/payloads/`. A bridge test (`crates/mobile/tests/payloads/`) makes each one again from a copy of its fixture and fails when its file no longer says the same; `WRITE_SAMPLES=1 cargo test --locked -p vivarium-mobile --test payloads` writes the ones that differ. The few that no code makes are written by hand and are named in that test.

Jest has two projects (`jest.config.js`): `app`, for React Native, and `editor`, for the editor page in jsdom. The editor tests compare with the engine's Markdown blocks through an example program. Build it first with `cargo build --locked -p vivarium-mobile --example editor_blocks`.

The lint (`mobile/eslint.config.mjs`) holds `rules-of-hooks` and `exhaustive-deps` over `src/` and `editor-web/`, and no comment there can switch them off. `useRead`, `useEngine` and `useRemade` take their list of dependencies like React's hooks. In the last two, what must make one of them run again without being used by it goes in the list after. An effect that follows only some of what it reads, reads the rest through `useEffectEvent`.

`gdd/checks/mobile.sh` runs after `gdd/checks/install.sh`. It adds the targets, tests and lints the bridge, generates the pieces, type-checks and runs Jest.

## On the device

The author space is the folder «Espacio de autoría» in the app's documents. The Files app shows it («Todo vive en este iPhone, en Archivos › Vivarium.», "Everything lives on this iPhone, in Files › Vivarium"). A first launch holds only the space's marker.

State that belongs to this device alone is kept outside the documents, under `Library/Application Support/device`: among it, what the author wrote and no file of the space has yet. It does not travel and does not show in Files. Keys are in the Keychain.

The phone's own lists in the space, under `.vivarium/phone/`, are written by the app alone: nobody can mend one from a phone. When the requests that wait for the Mac, the records that wait for it, what both last agreed of the notes, the new trees left for later or where each folder copied in came from cannot be read, the next write puts the file aside as `….unreadable-1`, never over another, and begins a new one. The lists of what waits for her choice between two texts stay as they are, and the screen of the choice says they cannot be read.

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
