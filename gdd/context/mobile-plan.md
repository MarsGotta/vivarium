# The phone and tablet version: plan

The decisions behind this plan are in `owner-decisions.md`, under «The phone and tablet version». The design is `design/mobile/`, and its board `MovilModelo.dc.html` says where each piece of the Mac lives on the iPhone and the iPad.

## Stack (checked 2026-12-20)

| Piece | Version | Why |
|---|---|---|
| Expo SDK | 58 (React Native 0.88.2, React 19.3) | The only stable SDK that meets `@kimen/react-native` 0.14.0's peers (React Native ≥ 0.87, React ^19.2.3) |
| Expo Router | 58.1 | Tabs on the iPhone, a sidebar on the iPad |
| `@kimen/react-native` | 0.14.0 | Native Kimen components, same contracts and tokens as the web |
| `uniffi-bindgen-react-native` | 0.31.0-8 (jsi2), with UniFFI 0.31 | Calls the Rust crates from React Native as a Turbo Module |
| Builds | `expo prebuild` and Xcode, locally | The Rust module rules out Expo Go; no EAS and no Expo account |

The pnpm workspace keeps isolated `node_modules`; Expo needs no hoisting.

## Layout

- `mobile/`: the Expo app (`vivarium-mobile-app`).
- `mobile/native/`: the native module (`vivarium-bridge`) that `ubrn` generates from `crates/mobile`. Its generated code, the xcframework and `ios/` are not committed.
- `crates/mobile/`: the bridge crate. It exports a small API over the engine and holds no logic of its own.
- `crates/core` and `crates/engine` are shared as they are. The engine compiles for `aarch64-apple-ios` and `aarch64-apple-ios-sim`, bundled SQLite included. A device build sets `IPHONEOS_DEPLOYMENT_TARGET`.

## What changes in the engine for the phone

- **No processes.** iOS apps cannot start processes. The engine's only production use of one on the phone's path is `store/git.rs`, the version history. On the phone the store keeps versions as files in the work's folder, as the canvas proposes, behind the same interface the Mac uses with git. The AI launchers, Finder and the bring-in harness never run on the phone.
- **Same rules.** Every id and path still resolves through `store::Directory`, and every write still goes through the store.

## The Mac as the hub

- **Pairing.** Ajustes › Conexiones on the Mac shows «Conectar un iPhone o iPad» with a QR code. It carries a one-time secret and the Mac's public key. The phone keeps the Mac's identity in the Keychain, and the Mac keeps the list of paired devices, each of which can be removed.
- **Finding each other.** Bonjour on the same Wi-Fi (`_vivarium._tcp`, which needs the iOS Local Network permission), and over Tailscale, the Mac's tailnet name remembered at pairing. No cloud and no relay.
- **The channel.** Mutually authenticated and encrypted with the keys exchanged at pairing. The Mac listens only while Vivarium is open and the author has a paired device.
- **Sync.** The phone sends its changes with the state it last had from the Mac. The Mac merges with git, keeps the history and sends back the new state. A conflict in the text reaches the author with both versions, and she chooses. Versions saved on the phone join the Mac's history at this point.
- **AI through the Mac.** The phone sends a chat, a review or a draft request. The Mac first takes in the phone's changes, runs Claude or Codex with Vivarium's tools on its copy, and sends the proposals back with their exact raw text. The author accepts on the phone, which writes through its own store; the change goes back at the next sync. Requests made away from the Mac wait in a visible queue.
- **Dictation** is the iOS system dictation, offline. Media are never sent to an AI.

## The editor

Decided by a spike on 2026-12-20: the phone runs the desktop's own editor, `ui/src/editor/` unchanged, inside a `react-native-webview` page built from it (`pnpm editor` in `mobile/`). The editor holds blocks and never writes Markdown; the engine's `Document::compose` keeps the bytes of every untouched block, on both platforms. Every Markdown file of `fixtures/` comes back byte-identical with no edit, and one edit changes only its paragraph. The bridge passes Markdown as bytes, never as UniFFI strings, which drop a leading byte order mark.

## Saving, versions and sync

- **Saving on the phone.** A save writes the part through the engine's store, as on the Mac, without git. The store's version history sits behind one interface with two sides: git on the Mac, files on the phone.
- **Versions on the phone.** Where the Mac would record a version (the automatic one after five minutes without typing, a named one, the close of a part), the phone writes a snapshot: the changed files and a small manifest (name, time, the files) in its own folder under `.vivarium/`. Nothing there is a cache; it waits for the Mac.
- **Where it lives (built 2026-12-21).** `store/side.rs` is the one interface (`History`) with the git side (`versions`, unchanged) and the files side (`store/versions/files.rs`). The engine started with `Engine::start_on_phone` registers the space with the files side when it opens it; on iOS git never keeps anything. A snapshot is `.vivarium/phone/versions/<id>/` (`manifest.json` written last, and the changed files under `files/` by their path in the space); the base is `.vivarium/phone/base.json`. A named version, the close of a part and the automatic version after the same five minutes without typing write snapshots; nothing of it starts a process, and a test runs a session with a `git` that records any call to prove it.
- **The phone's base.** The phone remembers the Mac's commit it last received and the hash of every file it got with it. A file whose hash differs is a change of the phone's.
- **A sync.** The phone sends its base, its snapshots in order and its changed files. The Mac starts from that base, records each snapshot as a version with its own time and name, records the phone's current state, and merges the result into the work as git merges. When the merge is clean, the Mac records it and sends back the files that differ from the phone's and its new base. When the same text changed on both, the Mac records nothing for that file and sends both texts with their common base; the phone keeps its own text, marks the file and shows the author both versions to choose from. Her choice is a change like any other and travels at the next sync.
- **Media** travel by hash, once.

## Order of work

1. Foundations: the Expo app, the bridge and the engine on the iOS simulator. Done as a spike on 2026-12-20; screenshots of a fixture space read through Rust.
2. Vivarium's native theme for Kimen (the tokens of `design/canvas/vivarium.css`), the iPhone's four tabs (Ramas, Raíces, Cuaderno, Tú) and the iPad's 320 px sidebar, light and dark.
3. Bienvenida, Biblioteca, Nuevo árbol and Traer un árbol (P1–P4) and Tú.
4. Writing a part (P5): the editor spike, then the screen, its toolbar pinned to the keyboard, versions as files.
5. The hub on both sides: pairing, sync, conflicts and AI requests (P7–P9 on the phone).
6. The rest of the boards in waves: Comprobar and Cierre, Raíces and the map, Cronología and Canon, Cuaderno, Métricas, Tu voz, Ajustes and Salud, and the work's documents.

## Testing

The `mobile` gate (`gdd/checks/mobile.sh`) runs the bridge tests, clippy on the iOS simulator target, the generated pieces, `tsc` and Jest. The desktop gates still run on every change that touches the shared engine or editor.

- Rust: the bridge's own tests and the engine's tests, which already cover every rule the phone shares.
- React Native: Jest with `@react-native/jest-preset`, with `@kimen/react-native` transformed as its README says.
- On the simulator: journeys that find views by `testID`, and screenshots compared with the boards in `design/mobile/`, light and dark, iPhone and iPad.

## The Cuaderno and the pages of Tú (built 2026-12-21)

- **Reads.** `crates/mobile/src/notebook.rs` returns the desktop's own payloads as JSON from the engine functions the Tauri commands call: the notebook and the places that still tell a retired version, the calendar, «Dónde estamos» (on the author's clock, which the app hands the bridge as `now` and her offset), the metrics, the project's health and her voice. The metrics and the health open the work for indexing first, as the desktop does when she opens a tree.
- **Writes**, through the store as on the desktop: a new decision, her voice edited by hand and the two fixes of Salud the phone can make (who keeps a repeated alias, and reading the index again). Polishing the voice needs the AI and waits for the Mac.
- **Words of a part.** `Engine::saved_words` counts the saved text of a part without making it the open one, so Entregas can tell a draft from a part still to be written without disturbing the part she is writing.
- **Index freshness.** A craft row of the index cache carries `rules:revision:tracked-words`; `stale_branches` took the last part as the revision and reported every branch as stale, so Salud always said «índice desactualizado». It now takes the second part.


## The AI through the Mac (built 2026-12-21)

- **Requests.** The hub's protocol is version 3. A paired phone may send `ai` requests (`crates/engine/src/mac_ai.rs`): `send` (a chat message or the retry of one, with the context the desktop chat sends: the part, her selection, the panel), `watch` (a run's progress; the Mac holds it a few seconds for news, so a lost connection loses nothing), `conversations` and `conversation` (list and reopen), `decide` (accept with the exact raw text, or set aside with or without a reason), `stop`, `draft` and `draftState`. An unpaired or removed phone gets no answer, as for the sync.
- **The Mac's side** (`engine/phone_ai.rs`) opens the work and the part on the Mac's own copy and starts the very runs the desktop starts (`start_chat`, `draft_action`, `decide_chat`); the run's events are followed through a tap on the same event channel the app already receives. It never moves the author from a part she typed in lately: the request waits (`busy`). Each request that starts something carries the phone's own id, which the Mac remembers (`ai-seen.json` in the hub's folder), so a request whose answer was lost is never run twice.
- **Before and after.** The phone syncs before it sends or decides, so the Mac works on her latest text; a decision is carried out by the Mac's engine (one implementation of proposals, decisions and the record of rejections) and its result reaches the phone by a sync. The phone never applies model text.
- **The queue.** What she asks while the Mac is away is kept on the phone in `.vivarium/phone/ai-queue.json` (outside what travels with the space), shown under the conversation as «Esperando a tu Mac», and sent in order when they meet; a request leaves the queue only when the Mac says it took it.
- **Entry points.** The toolbar's IA, the comments' «Responder» and «Mandar a la IA», Comprobar's Consistencia and Corrección and the close's «Preparar con la IA» all ask through the chat, so their proposals come back as chat proposals, not as review comments or the close's own list (those live in the Mac's hidden files, which do not travel). «Pulir mi voz» is a setting on the desktop (`set_voice_polish`), «Atribuir con la IA» is a run of its own (`attribute_canon`) with no request in this protocol, and «Preguntar sobre esta raíz» has no part to hang a chat on: the three stay drawn and disabled.
