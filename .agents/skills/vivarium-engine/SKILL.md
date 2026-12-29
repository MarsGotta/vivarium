---
name: vivarium-engine
description: Use when writing or reviewing Rust in Vivarium (crates/core, crates/engine, src-tauri), a Cargo.toml, tauri.conf.json or Tauri capabilities, an MCP tool, an agent spawn, or anything that reads or writes the author's folder. Covers errors, async, the write path, the watcher, SQLite, git, the agents, dictation and lints.
---

# Vivarium engine (Rust)

This skill holds the project's own Rust rules. Read it together with:

- `vivarium-architecture`, for where code goes;
- `vivarium-domain`, for the vocabulary and the principles;
- `rust-best-practices` and `tauri-v2`, for general Rust and Tauri 2 practice.

Each rule here exists because breaking it either loses the author's text or makes the gates lie. The evidence is in `gdd/context/toolchain-findings.md` and `gdd/context/integrations-findings.md`; read the relevant section before changing a rule's approach. Versions and flag strings there are dated research: check them again on the pinned versions.

## Toolchain and crates

- **The toolchain is pinned in `rust-toolchain.toml`** with `rustfmt` and `clippy`. Use edition 2024. Do not bump the toolchain inside a product change; it is a change of its own.
- **Three crates:** `vivarium-core` (`crates/core`), `vivarium-engine` (`crates/engine`) and `vivarium-app` (`src-tauri`).
- **The core is synchronous and pure** (`vivarium-architecture` rule 1). The proposed form gate bans `tokio`, `tauri`, `rusqlite`, `git2` and `notify` from its dependency graph, and `tauri` from the engine's. If a core function seems to need one, pass the data in instead, or move the function out to the engine.
- **Every dependency is a decision.** Add one only when a change needs it, and say why in your report.
  - Prefer maintained crates with permissive licenses. The project's own license is still open, and so is the license allowlist: `notify` is CC0-1.0, `spellbook` MPL-2.0, and the RLA-ES dictionary GPL, LGPL or MPL.
  - Pin fast-moving crates exactly (`rmcp`, and anything 0.x that touches a contract). `Cargo.lock` is committed.

## Errors

- **Typed errors per module,** with `thiserror`, named after what went wrong in the domain (`RootNotFound`, `ExternalEditConflict`), not after the library that failed.
- **No `unwrap`, `expect` or `panic!` outside tests.** The one exception is an invariant at startup that would make the app useless, with a message that says which invariant. A panic in a command can leave the engine in a broken state, with the author's work unsaved.
- **At the Tauri boundary,** errors become one serializable shape: a stable `code` the UI can switch on, plus details for logs. User-facing wording lives in the UI's copy catalog, not in Rust strings.
- **`anyhow` only in `src-tauri` setup code,** if at all. Library crates return typed errors.

## Async and threads

- **Async only at the engine's I/O edges,** on `tokio` directly; the engine does not depend on Tauri. Rules in the core are plain functions.
- **Blocking work goes off the async threads.** SQLite, git, hashing large trees and long computations run in `spawn_blocking` or a dedicated worker thread. Blocking an async task freezes every command behind it.
- **Nothing the AI does blocks the editor.** Agent runs are background tasks that report through events; a command that starts one returns at once with an id. The author keeps writing while a run goes on.

## The write path (the part that must not fail)

All writes to the author's folder go through the `store` module. Inside it:

1. **Check before writing.** Compare the file's current on-disk hash with the hash recorded when it was last read. If they differ, someone changed it outside Vivarium: raise an `ExternalEditConflict` and write nothing. The watcher alone cannot be trusted for this, because macOS file events are advisory and coalesced.
   - When the author chooses which version to keep (E16), first record the outside version as a version. Then write the chosen text with the new on-disk hash as the base. Nothing is lost either way.
2. **Never re-serialize what did not change.** Keep the original bytes of a document and splice in only the blocks that changed; unchanged content comes out byte-identical.
   - The core parses Markdown into blocks for the editor and formats changed blocks back. The editor never parses or serializes Markdown (`vivarium-ui`).
   - A block the editor cannot model travels as a read-only block carrying its original bytes.
3. **Split front matter before the body reaches any editor or formatter,** and re-attach it byte for byte.
   - YAML is edited as data: never as text in the editor, and never by reading it into a struct and writing the struct back.
   - Change only the lines of the keys that changed. Everything else stays as it was: unknown keys, other tools' `x-` keys, comments, key order and quoting. OKF makes keeping unknown keys a MUST.
   - New values that look like numbers, booleans or dates are quoted.
4. **Write atomically.** Write a temp file named `.<name>.vivarium-tmp` in the same directory, `fsync` it, `rename` it over the target, then record the new hash. A crash mid-save leaves either the old file or the new one. The watcher and the index ignore temp files, and startup removes any left behind.
5. **Then record and version:**
   - Append each decision to `.vivarium/decisions.jsonl`: acceptances, rejections with their reason, drafts and rewrites. A rejection writes no prose but is still logged (E37). Autosaves of the author's typing are versions, not decisions. The log is append-only and never rewritten.
   - Group changes into git versions after a pause, when a proposal is accepted and when a cycle closes. The pause is a named constant in `store`, set by the brief that adds versions.
6. **Text is UTF-8.** Keep the author's line endings and trailing newline as they were.

Offsets between Rust, macOS and the editor follow the one unit in `vivarium-architecture`.

## Watching for outside changes

- **Debounce file events, and treat rescan or unpaired rename events as "this subtree is dirty, rescan it".** Never try to pair events.
- **Suppress the echo of the app's own saves,** using the recorded hash; a save made by Vivarium must not come back as "changed outside".
- **Ignore `.vivarium/`, `.git/` and Vivarium's temp files** inside the watched tree.
- **After any burst of events, the index must equal a fresh full scan.** That is the property tests check.

## The index (SQLite)

- **The index is a cache under `.vivarium/`,** outside git and deletable at any time; `.gitignore` covers `index.sqlite*`. Deleting it and rebuilding must give identical query results. Never store a fact only there (`vivarium-domain` lists the ones that belong in files).
- **The proposed driver is rusqlite with bundled SQLite and FTS5,** pending the brief that adds the index. Keep exactly one `libsqlite3-sys` in the dependency tree.
- **Spanish search needs an explicit diacritic policy.** Test `año` against `ano`.

## Git

- **The `store` owns git.** No other module runs git commands or opens the repository. The author never sees git words in the UI: versions, not commits.
- **One repository per author space,** created only with the author's permission.
- **Versions are only ever added.** Restoring a branch, undoing a migration or going back to the version from before (E11) creates a new version. Never reset, rebase, amend, force or prune.
- **Commits use the author's configured git identity, or a fixed local one.** Never invent a person's name.

## The MCP server

- **The MCP server is the agents' only way in.**
  - Tools: read context, query the graph, submit proposals. None of them writes the author's folder, and every tool except `submit_proposal` declares `readOnlyHint`.
  - The list of tools is an allowlist checked by a contract test.
  - **Tools take root and branch ids, not paths.** Where a path is unavoidable, canonicalize it. Refuse anything outside the open work (or the author space, for voice and practice), any symlink leaving it, and anything under `.git/`. Tests cover `..`, absolute paths, symlinks and Unicode-equivalent names.
- **Transport:** Streamable HTTP on `127.0.0.1` with a random bearer token for each run. This is the research's proposal (`integrations-findings.md` §5); the brief that adds the server confirms it.
  - Keep rmcp's default `allowed_hosts`, which accepts loopback only; never call `disable_allowed_hosts`.
  - Call `enforce_origin_validation()`, so any request carrying an `Origin` is refused; the CLIs send none.
  - Check the bearer token in a tower layer in front of the service, because rmcp's own auth is OAuth.
  - The token goes only into a `0600` per-run config file in the app's private temp directory, never into the author space and never into logs. The file is deleted when the run ends.
  - Pin `rmcp` exactly; every upgrade re-runs the contract suite.

## Spawning Claude Code and Codex

- **Use the user's own binaries,** never patched, bundled or installed by Vivarium.
  - Resolve each binary once, from the login shell's PATH plus the documented install locations: an app opened from Finder does not get the shell's PATH. Show the path in Settings and let the author correct it.
  - When Claude Code is missing, the offer to install it (E03) opens Anthropic's own install instructions. Vivarium never downloads or installs it until the terms question in `integrations-findings.md` §3 is answered.
- **Build each child's environment from an allowlist:** `HOME`, `USER`, `LANG`, `TMPDIR`, the resolved `PATH`, and what the route requires. Never pass the app's environment through: `ANTHROPIC_*`, `CLAUDE_CODE_OAUTH_TOKEN` and `OPENAI_*` never reach the child. In `-p` mode Claude Code uses an `ANTHROPIC_API_KEY` whenever one is present, billing that key instead of the author's subscription.
- **One argument-list function per CLI,** each pinned by a snapshot test. The exact flags are in `integrations-findings.md` §3–§4.
  - **Claude Code:**
    - `-p`, `--output-format stream-json --verbose`;
    - `--strict-mcp-config --mcp-config <per-run file>`;
    - `--setting-sources user` and `--settings '{"disableAllHooks":true}'`;
    - read-only `--tools`, write tools in `--disallowedTools`, `--permission-mode dontAsk`.

    Require version 2.1.302 or later. Abort the run unless `system/init` lists `vivarium` as connected, because a bad config entry is otherwise skipped in silence.
  - **Codex:**
    - a permission profile that lets a command read only what the system needs, write nothing and reach no network, over the read-only sandbox, with approvals `never`;
    - `code_mode_host` left on, because the current models call every tool through it;
    - the `vivarium` server with `required = true` and `default_tools_approval_mode = "approve"`, passed through `-c` overrides.

    Never set a per-run `CODEX_HOME`, which holds the user's login. Refuse `--trust`, `--dangerously-*`, `workspace-write` and `danger-full-access`. Codex's sandbox does not cover MCP tools, so read-only comes from the tools themselves.
- **Credentials:** never read Claude's credential files or Keychain items. Codex tokens exist only if the "Sign in with ChatGPT" route is chosen, under the rules in `vivarium-domain`.
- **Check the author's tree after every run.**
  - When the run starts, record the hash of every file outside `.vivarium/` and `.git/`.
  - When it ends, every changed file must match a hash the `store` recorded during the run; the author's own saves count.
  - Any other change is reported to the author, and the run's proposals are held. Nothing is reverted automatically.
  - Inside `.vivarium/`, only the engine's own writers change files.
- **Treat agent output as untrusted input.** Parse it against a schema, validate referenced paths and roots, and drop anything that is not a well-formed proposal.

## Dictation

The runtime is not chosen (`integrations-findings.md` §7). Whatever runs it:

- the model is downloaded only on request, with its size shown, pinned by SHA-256 and able to resume;
- the build itself downloads nothing;
- audio stays in memory and is never written to disk or sent anywhere (E34);
- text arrives per pause, not live;
- the credits carry the model's CC BY 4.0 attribution.

## Tauri commands and events

- **Commands are thin:** validate the input, call one engine function, map the error. Their payload types are generated for TypeScript as `vivarium-architecture` says.
- **Write commands generic over `R: tauri::Runtime`** so they can be tested with Tauri's mock runtime.
- **Capabilities are minimal.** The webview gets no filesystem, shell or HTTP plugin. Everything goes through Vivarium's own commands.
- **Debug-only plugins (such as the WebDriver plugin used by the start gate) are registered under `#[cfg(debug_assertions)]`** and must never reach a release build.

## Logging and privacy

- **Use `tracing`.** Never log prose, root contents, prompts, tokens or file contents. Log ids, paths relative to the author space, and sizes.
- **Nothing leaves the computer** except what the author started: the agent calls, and the copy in the cloud, once connected. No telemetry.

## Lints and size

The proposed form gate (`toolchain-findings.md` §2, not sealed yet) runs rustfmt and Clippy with `-D warnings`, plus:

- `too_many_lines` at 50;
- `unreachable_pub`, which flags `pub` items the crate never exports;
- a complexity limit of 10, with the tool still to be chosen (lizard or Clippy's `cognitive_complexity`).

Never silence a gate from product code: no `#[allow]` or `#[expect]` on a lint the gate denies, because an attribute in the source overrides `-D`. Split the function, or ask with `question:`.

Write small functions with one job each. A long `match` usually means a table, or a type that should carry the behavior.
