---
source: Written for this repository from the dated copies in gdd/context/ (toolchain-findings.md, angular-build-findings.md, integrations-findings.md and the tool-*, tool-ng-* and ref-* files in gdd/sources/ they cite)
date: 2026-12-08
---

# Recipe: a Tauri 2 desktop app with a Rust engine and an Angular UI (macOS)

This recipe extends the software and web recipes for this kind of product. It is the plan of 2026-12-08, corrected on 2026-12-30 where the project took another way. The gates that exist are in `gdd/gates.yaml`, and how to run everything is in `docs/development.md`.

## The rungs here

- **form** checks the code without running it.
  - Rust: rustfmt, Clippy (`-D warnings`, `too_many_lines` 50, `unreachable_pub`), a cyclomatic-complexity check (≤10, lizard), and cargo-deny bans that keep `tauri`, `tokio`, `rusqlite`, `git2` and `notify` out of `vivarium-core` and `tauri` out of `vivarium-engine`.
  - UI: `ngc` with `strictTemplates`, since plain `tsc` does not check templates. Also ESLint with typescript-eslint and angular-eslint (`complexity` 10, `max-lines-per-function` 50, an explicit template complexity, accessibility rules) and dependency-cruiser boundaries.
  - The gate is sealed against inline suppression: ESLint `--no-inline-config`, and Clippy `-F` for the size lint.
- **piece** tests one piece: `cargo test` for the core's rules, and `node --test` for TypeScript that imports nothing from Angular.
- **together** tests pieces as they meet. On the engine side: real temp directories, a temp git repository, a SQLite file, the MCP server with a real client, and a fake agent executable. The phone's bridge has its own tests, and its screens use Jest. The Angular components have no tests of their own: the built app covers them.
- **whole** runs the built app.
  - Steps: `ng build`, then `tauri build --debug --no-bundle` with a gate-owned config that clears `beforeBuildCommand`, then `node --test` with WebdriverIO 9 driving the debug build through its WebDriver plugin.
  - The app opens a seeded temp author folder and must show a value read through engine → command → UI.
  - `tauri-driver` does not work on macOS. The WebDriver plugin is registered only under `#[cfg(debug_assertions)]` and never ships.

## Pins

The versions in use are in `rust-toolchain.toml`, `package.json`, `ui/package.json`, `mobile/package.json`, `gdd/checks/package.json` and the lock files.

| Tool | What to know before raising it |
|---|---|
| TypeScript | Angular 22 requires `>=6.0 <6.1`; typescript-eslint and dependency-cruiser exclude 7.0 |
| Angular | `@angular/build` pins its own Vite |
| pnpm | Its one-day release delay is non-strict by default; setting it makes it strict |
| Playwright's WebKit | The engine closest to WKWebView |
| Kimen (`elements`, `tokens`, `angular`, `react-native`) | Exact, all four together. Pre-1.0, releases weekly |
| TipTap | Exact. No `@tiptap/markdown`, no Pro or Cloud packages |
| rmcp | Exact. Validate Origin yourself; keep the default allowed hosts |
| cargo-deny | Installed by `gdd/checks/install.sh`, checked by its hash |

## What selects by changed files

ESLint (file arguments) and dependency-cruiser (`--affected`) select by changed files, and `cargo test` by package. cargo-deny and `ngc` run on the whole project.

## Not in use

The research of 2026-12-08 also proposed nextest, property and snapshot tests, Vitest, mutation testing and scanners for secrets and dependencies. None is installed. The findings in `gdd/context/toolchain-findings.md` say what each would bring.

## Risks that usually need a gate here

- **Byte stability of saved Markdown.** Run a round-trip corpus with Spanish prose and edge cases.
- **Write integrity around agent runs.** Hash the tree before and after, allowing the author's own saves.
- **External edits.** Compare the hash before saving.
- **Index rebuild equality.**
- **The agent spawn contract.** Snapshot the arguments and the environment allowlist.
- **The MCP surface.** Check the allowlist, the token, and the Origin and Host headers.

The tests each one needs are in `gdd/context/integrations-findings.md`.

## CI

There is none. The research proposed GitHub Actions on `macos-latest` (macOS 26 arm64; free for public repositories). The image had Rust and Xcode, but Node only up to 24 and no pnpm, so both would be installed. Pin actions to commit SHAs or use the workflow lockfile; zizmor checks the workflows.
