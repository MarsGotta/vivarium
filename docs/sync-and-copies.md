# Keeping the text safe and moving it between devices

This page explains how Vivarium writes the author's files, keeps versions of them, and passes them from one device to another. It is for developers who change the engine, the sync or the cloud copy.

Related pages: [architecture](architecture.md), [file format](file-format.md), [the phone app](mobile.md), [the assistants](assistants.md), [development](development.md).

## The write path

The author's folder holds plain files. Every write to it goes through the engine's store (`crates/engine/src/store.rs`).

The editor saves after a pause in typing. `SaveScheduler` in `ui/src/rules/autosave.ts` decides when, and the phone uses the same class. One save runs at a time, and it also runs at once when something is about to leave the branch.

A save says which bytes the new text is based on, as a SHA-256 hash. The store then does this:

1. Writes the new text to a temporary file next to the target and flushes it to disk.
2. Checks that the target still has the expected hash.
3. Moves the target aside and reads it again from there.
4. Moves the temporary file into place, only if nothing has appeared there meanwhile.
5. Removes the file it set aside, if it still holds the expected bytes. If it does not, it puts it back.

If the file is not what the text was based on, the write returns `WriteError::Changed` and nothing is written. A volume that cannot exchange two files gets no save at all. A new file is created without replacing anything. A save that was interrupted half way is restored when the work opens (`restore_interrupted_saves`).

After a write, the store notes the file as waiting for a version.

## Changes from outside

Another program can change the files: a text editor, a script, a cloud folder. On the Mac, the engine polls for this in two places.

| Watcher | Looks at | What it does |
|---|---|---|
| `watch` in `engine.rs` | the open branch | Compares the file's hash with the one the editor holds and reports a change once. |
| `engine/outside_files.rs` | every Markdown file of the open work | Waits until things are quiet, then records and reports what changed, appeared, disappeared, was renamed or cannot be read. |

The bytes the other program wrote go into a version named «Cambio hecho fuera de Vivarium» ("Change made outside Vivarium"). When a work opens on the Mac, files that changed while Vivarium was away are reported too.

The author is asked only in one case: the editor holds unsaved text for a file that changed. The unsaved text goes into its own version, without touching the file. The app then shows «Hay dos versiones de {label}» ("There are two versions of …") with «Seguir con la de fuera» (take the outside one), «Mantener la mía» (keep mine) and «Ver diferencias» (see the differences).

In every other case the editor shows the new file and a notice that asks nothing. It offers «Ver qué cambió» (see what changed) and «Volver a la de antes» (go back to the one from before).

## Versions

A version is a git commit in the repository of the author's space. A space may also keep no versions, if the author declined them.

### When a version is made

| Trigger | Name of the version |
|---|---|
| A long enough pause after saving (`PAUSE` in `store/versions.rs`) | «Automática» |
| Around actions that change the work: accepting or undoing a proposal, changes to trees, roots and levels, closing a work, quitting, connecting a copy | «Automática», or a name that says what happened |
| A change made by another program | «Cambio hecho fuera de Vivarium» |
| The author asks, with «Guardar versión con nombre…» | the author's name for it |
| Closing a part | a record of the close |

A named version has a name of at most 80 characters, unique within its branch (`engine/named_version.rs`). If git refuses a commit, the files stay waiting and are tried again.

### Restoring

«Versiones» lists the versions of a branch. «Recuperar esta versión» (recover this version) first records any text that is in no version yet. It then writes that version's exact bytes over the file and records a new version. Nothing is removed from the history.

### Git on the Mac and on the phone

The Mac runs the `git` command (`store/git.rs`). It runs it with hooks, the file system monitor and commit signing turned off, and with no transport allowed except for the cloud copy. It never walks up to a repository that encloses the space. A version is built in a private index, so git never runs the author's filters.

The phone cannot start processes. It answers the same commands with libgit2 (`store/phone_git.rs`, behind the `phone-git` feature). The phone also keeps file snapshots beside its commits (`store/side.rs`). Those snapshots are what the sync with the Mac sends.

Commits use the name and email of the git configuration. When that has neither, they are signed `Vivarium <vivarium@localhost>`.

The history is never rewritten, and a push is never forced. Device caches and temporary files under `.vivarium/` are not versioned.

## The copy in the cloud

«Copia en la nube» is a private git repository that holds the space. Each version is uploaded as it is made. The app brings what other devices wrote when it opens or comes back to the front, and when the author presses «Poner al día» (catch up). The code is in `engine/cloud.rs`, `engine/cloud/` and `store/cloud/`.

### Connecting

There are two ways.

**«En GitHub».** Vivarium signs in as the GitHub App `vivarium-app`, with GitHub's device flow (`crates/engine/src/github/`). The app holds a public client id and no secret.

1. The app shows a code, and the author types it in the browser. The code expires.
2. Vivarium creates a private repository named after the space. If the name is taken, it tries the name with a number.
3. If the App is not yet installed in the account, the author makes a second visit to the browser to install it («Falta un paso en GitHub», "One step left on GitHub").

Vivarium writes only to a private repository. It talks to GitHub over HTTPS and follows no redirects.

**«En otro sitio».** The author gives the address of a repository, a «Usuario» (user) and a «Clave de acceso» (access key). The address is HTTPS with no user inside it, or an absolute path to a local folder.

Keys and tokens are kept in the Keychain: on the Mac through `git credential-osxkeychain` (`src-tauri/src/cloud_keys.rs`), on the phone through `expo-secure-store`. They are never put in the author's folder. GitHub tokens expire and are renewed.

A repository is taken only if it is empty or already a copy of a Vivarium space. If it holds another copy that this space does not know, the app asks «Ya hay una copia de {space}», with «Sí, juntarlas» (join them) or «No, crear otra copia» (make another copy). A space without versions, or one inside iCloud Drive, cannot be connected. «Moverla» (move it) takes a space out of iCloud.

A list in the app's own data notes which folders this installation connected. So a folder that was copied from somewhere never talks to a copy by itself.

### What does not go up

| Stays on the device | Where the rule is |
|---|---|
| Files over the upload limit (`MAX_UPLOAD`) | `store/cloud.rs` |
| Caches, temporary files, removed files and other device state under `.vivarium/`, the SQLite index, lock files | `store/cloud/files.rs` |
| Folders the space does not use, hidden files other than `.vivarium/` | `store/cloud/files.rs` |
| Links, unreadable files, names with a line break, paths too deep or too long | `store/cloud/files.rs` |

The page lists the files that stay, with the reason. If an older version holds one of these files, the copy gets a second line of the same versions without it (`store/cloud/image.rs`). The history on the device is not changed.

### Uploading and bringing

```mermaid
sequenceDiagram
    participant A as Device A
    participant C as Copy
    participant B as Device B
    A->>A: record a version
    A->>C: push
    B->>C: fetch (opens, comes back, or «Poner al día»)
    B->>B: join both histories
    B->>B: write the files through the store
    B->>C: push the joined version
```

A background worker (`engine/cloud/worker.rs`) pushes whenever there is a version the copy lacks. A push that is refused means another device got there first, so the worker brings before it pushes again.

The join first decides, then lands. The files are written through the store, over the bytes the join read. Then one commit joins both histories. A landing that is cut is resumed.

The first upload of a large space goes in steps of versions, and a step that fails resumes from the last one that arrived.

### Joining two devices' changes

| Kind of file | What joins by itself |
|---|---|
| Text | Changes to different paragraphs. Inside one paragraph, lines join when an untouched line separates them. |
| Front matter | By key. Lists such as properties and connections join item by item. |
| JSON records | By key, and list items by id. |
| Logs (`.jsonl`) | The lines of both. |

The text join is in `crates/core/src/join.rs`, and the record join in `store/cloud/union.rs`. Some records cannot hold both sides: when two values conflict, this device's value stays and the other remains in the versions. A comment reworded on both devices keeps the other wording as a reply. Things that belong together, such as a part with its comments, are kept whole (`store/cloud/things.rs`).

The author is asked in these cases:

| Case | Choices |
|---|---|
| Both changed the same passage | «Seguir con la del {device}», «Mantener la de este Mac», «Dejar las dos» (keep both) |
| Both changed a file that cannot be joined | one version or the other |
| One device deleted it and the other changed it | «Quedármela» (keep it), «Eliminarla también aquí» (delete it here too) |

The author can also pick «Decidirlo después» (decide later). Meanwhile the file holds this device's version, or stays in place if the question is about a deletion. A question is a small file under `.vivarium/questions/`. It holds git ids and no text, and it travels with the copy, so another device can answer it. The losing version stays in the history. An answer can be taken back with «Deshacer».

### When something fails

| State shown | Meaning and what happens |
|---|---|
| «1 cambio por subir», «{count} cambios por subir» | No connection. Retried by itself. |
| «No se ha podido subir», «Sin sitio» | The upload failed or the copy is full. Retried after a longer wait. |
| «Hay que volver a entrar» | The key or token is refused. A GitHub token is renewed once first. |
| «No encontramos tu copia» | The repository or its branch is gone. The author can look for it or make another. |
| «Tu carpeta está en iCloud» | Uploading stops until the folder is moved. |
| «Falta algo por traer» | The folder cannot take something the copy holds. |

The space stays whole on the device in every case.

### Disconnecting and bringing a space

«Desconectar…» forgets the settings and the key. It deletes nothing, on the device or in the copy.

A new device uses «Traer mi espacio» (bring my space) (`engine/cloud/bring.rs`). The folder must be empty. The files of the space come first, then each tree, and then the older versions. A download that is cut resumes, and «Parar» (stop) pauses it. Nothing is overwritten.

## The Mac as a hub for iPhone and iPad

The phone keeps its own copy of the space. When it reaches the Mac, the two pass each other their changes. The Mac side is `crates/engine/src/hub/`. The phone's calls are in `crates/mobile/src/sync.rs`.

### Pairing and the channel

Pairing happens once per device.

1. On the Mac, the author opens «Conectar un iPhone o iPad» in the settings. The Mac shows a QR code with its name, the fingerprint of its certificate, a one-use token, an expiry, the port and the addresses (`hub/offer.rs`).
2. The phone scans it and connects.
3. Both show the same six-digit code («Comprueba que el iPhone muestra este código.», "Check that the iPhone shows this code").
4. The author presses «Conectar» or «Rechazar» (reject) on the Mac.

- The channel is TLS 1.3 only. Both sides present a self-signed certificate and each pins the other's fingerprint.
- A certificate the Mac does not know is admitted only while the pairing window is open. Wrong tokens, silent connections and total connections are limited (constants in `hub/mod.rs`).
- The Mac listens only while the app is open and either a phone is paired or the pairing window is open.
- The hub's keys and list of phones are in the app's data folder, readable by the owner only. The phone keeps its own key and the Mac's details in the Keychain.

### Finding the Mac

The Mac announces itself with Bonjour as `_vivarium._tcp` (`hub/advertise.rs`). The phone tries Bonjour first and then the addresses it remembers (`mobile/src/model/meet.ts`). The Mac offers its IPv4 addresses on the local network and, if it has one, its Tailscale address (`hub/addresses.rs`). Local addresses are tried first.

### Messages

A message is a four-byte length and then JSON (`hub/wire.rs`). The size limit is small before pairing and larger after.

| Request | Carries | Use |
|---|---|---|
| `Pair` | token, device name | Pairing. |
| `Hello` | nothing | The Mac answers with the protocol number, its name, whether Claude and Codex are there, and the space. |
| `Sync` | space id and a `sync::Call` | Passing changes, notes and requests to move a tree to the Trash. |
| `Ai` | space id and an `AiCall` (`mac_ai.rs`) | Chat, drafts, readings, the close of a part and the rest of the assistants' work. |
| `BringIn` | space id and a `BringInCall` (`mac_bring_in.rs`) | Bringing files into the space. |

`PROTOCOL` in `hub/wire.rs` numbers the messages. If the Mac's number differs from the phone's, or the Mac does not know a request, the phone stops and says «Tu Mac tiene otra versión de Vivarium. Actualiza la que esté más antigua…» (update the older one).

The space id stops a phone from syncing with another space, or with an older copy of the same folder that lacks what was last sent.

### Passing changes

```mermaid
sequenceDiagram
    participant P as iPhone or iPad
    participant M as Mac
    P->>M: Hello
    M-->>P: protocol, space
    P->>M: Sync: base, snapshots, changed files
    M->>M: take what it lacks and join
    M-->>P: result and what the phone lacks
    P->>P: apply, ask about conflicts
```

The phone syncs when it comes to the front, shortly after a save, after a choice, on the first copy, when the Mac comes back, and when the author asks (`mobile/src/lib/sync-context.tsx`).

The Mac joins text with the same code as the cloud copy (`crates/core/src/join.rs`). Text goes first, then versions, then large files. A file the author is typing in, on either side, waits for a later round. A sync that is cut at any point resumes. Files that were moved or renamed are matched, and when a match is ambiguous both files are kept.

If both changed the same passage, the Mac records nothing for it. The phone shows «Dos versiones de «{name}»» with «Quedarme con la mía» (keep mine) or «Quedarme con la del Mac» (keep the Mac's). The phone never removes a tree itself: it asks the Mac to move it to the Trash.

Sync has its own limits and its own rule for which files travel (`sync.rs`). They are not the ones of the cloud copy. Only plain visible files travel, plus a short list of shared files under `.vivarium/`.

### Requests to the assistants

Claude and Codex run only on the Mac. A request made on the phone goes into a queue on the phone (`engine/phone_ai.rs`). The queue is sent when the Mac is connected, and offered again at intervals while something waits. It syncs first, then sends each request in order. A request leaves the queue only when the Mac has taken it, and the Mac remembers ids so that none runs twice. A busy Mac leaves it waiting. The phone does not apply a proposal from a chat by itself: the Mac writes the decision.

Decisions on review cards are different. The phone makes them on its own copy, keeps a record of each, and the next sync carries them to the Mac, which writes each one once (`engine/phone_records.rs`).

## The hub and the cloud copy on one phone

A phone can use both. They are separate paths into the same files and versions.

| | Sync with the Mac | Copy in the cloud |
|---|---|---|
| Needs | the Mac open and reachable | the internet |
| Passes the text between devices | yes | yes |
| Assistants, bringing files in, moving a tree to the Trash | yes | no |
| Brings a space to a new phone | yes, from the paired Mac | yes, «Traer mi espacio» |

## Where the code is

| Subject | Path |
|---|---|
| Writes, hashes, interrupted saves | `crates/engine/src/store.rs` |
| Versions and git | `crates/engine/src/store/versions.rs`, `store/git.rs`, `store/phone_git.rs` |
| Changes from outside | `crates/engine/src/engine/outside.rs`, `engine/outside_files.rs` |
| Text join | `crates/core/src/join.rs` |
| Cloud copy | `crates/engine/src/engine/cloud.rs`, `engine/cloud/`, `store/cloud/` |
| GitHub sign-in | `crates/engine/src/github/` |
| Hub channel and messages | `crates/engine/src/hub/` |
| Phone sync, both halves | `crates/engine/src/sync.rs`, `engine/phone_sync.rs`, `engine/phone_sync/` |
| Phone bridge for the copy and the sync | `crates/mobile/src/cloud.rs`, `link.rs`, `sync.rs` |
