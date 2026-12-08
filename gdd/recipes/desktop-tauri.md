---
source: Written for this repository from the dated copies in gdd/context/ (toolchain-findings.md, angular-build-findings.md, integrations-findings.md and the tool-*, tool-ng-* and ref-* files in gdd/sources/ they cite)
date: 2026-12-08
---

# Recipe: a Tauri 2 desktop app with a Rust engine and an Angular UI (macOS)

This recipe extends the software and web recipes for this kind of product. Versions are those of 2026-12-08. Every command is a proposal until the change that adds its gate tries and seals it.

## The rungs here

- **form** checks the code without running it.
  - Rust: rustfmt, Clippy (`-D warnings`, `too_many_lines` 50, `unreachable_pub`), a cyclomatic-complexity check (≤10; lizard is proposed, Clippy has no such lint), and cargo-deny bans that keep `tauri`, `tokio`, `rusqlite`, `git2` and `notify` out of `vivarium-core` and `tauri` out of `vivarium-engine`.
  - UI: `ngc` with `strictTemplates`, since plain `tsc` does not check templates. Also ESLint with typescript-eslint and angular-eslint (`complexity` 10, `max-lines-per-function` 50, an explicit template complexity, accessibility rules) and dependency-cruiser boundaries.
  - Seal form gates against inline suppression: ESLint `--no-inline-config`, and Clippy `-F` for the size lints, to be tried.
- **piece** tests one piece: `cargo nextest` for core rules, with `proptest` and `insta` (`INSTA_UPDATE=no` set by the gate); a plain Vitest node project for TypeScript that imports nothing from Angular.
- **together** tests pieces as they meet. On the engine side: real temp directories, a temp git repository, a SQLite file, the MCP server with a real client, and a fake agent executable. Tauri's mock runtime covers command wiring; it is unstable, so keep those tests few. On the UI side: a Vitest browser project on Playwright WebKit for framework-free browser code, and `ng test` (Angular's Vitest builder, WebKit) for Angular components, with the engine replaced at the IPC boundary.
- **whole** runs the built app.
  - Steps: `ng build`, then `tauri build --debug --no-bundle` with a gate-owned config that clears `beforeBuildCommand`, then WebdriverIO 9 with `@wdio/tauri-service` 1.5.1 driving the debug build.
  - The app opens a seeded temp author folder and must show a value read through engine → command → UI.
  - `tauri-driver` does not work on macOS. The WebDriver plugin is registered only under `#[cfg(debug_assertions)]` and never ships.

## Pins and versions

| Tool | Version | Notes |
|---|---|---|
| Rust | 1.100.1 | `rust-toolchain.toml` with rustfmt and clippy |
| Tauri | 2.13.0 | |
| Node / pnpm | 26.14.0 LTS / 12.26.0 | pnpm's one-day release delay is non-strict by default; setting it makes it strict |
| TypeScript | 6.0.3 | Angular 22 requires `>=6.0 <6.1`; typescript-eslint and dependency-cruiser exclude 7.0 |
| Angular / CLI | 22.3.2 / 22.3.0 | Zoneless and signals; `@angular/build` pins its own Vite |
| ESLint / typescript-eslint / angular-eslint | 10.16.0 / 8.75.0 / 22.8.0 | |
| dependency-cruiser | 18.9.0 | Name the gate tsconfig |
| Vitest / Playwright | 5.1.2 / 1.65.2 | WebKit is the engine closest to WKWebView |
| Kimen (`@kimen/elements`, `@kimen/tokens`, `@kimen/angular`) | 0.10.0, exact | Pre-1.0, releases weekly |
| TipTap core | exact pin | No `@tiptap/markdown`, no Pro or Cloud packages |
| cargo-nextest / cargo-deny / cargo-mutants | 0.9.152 / 0.22.3 / 27.1.0 | |
| StrykerJS | 10.1.1 | Plain Vitest node project only; it cannot run through Angular's builder |
| rmcp | 3.12.x, exact | Validate Origin yourself; keep the default allowed hosts |
| OSV-Scanner / zizmor | 2.7.1 / 1.33.1 | Pick Gitleaks 8.30.1 (frozen) or Betterleaks 1.10.1 when the secret scan is added |

## What selects by changed files

Vitest (`related`, `--changed`), ESLint (file arguments), dependency-cruiser (`--affected`) and cargo-mutants (`--in-diff`, `--file`) select by changed files. cargo-nextest selects by package (`rdeps(...)`). `ng test` selects by spec file only. cargo-deny, OSV-Scanner, zizmor and `ngc` run on the whole project. CodeGraph is initialized and can back the plan's `affected` map once there is code.

## Mutation

- **Rust:** cargo-mutants with nextest. A diff that only touches tests produces no mutants, so a small launcher maps touched tests to the code they cover.
- **TypeScript:** StrykerJS on pure TypeScript modules only. That is why UI rules live outside Angular.

## Risks that usually need a gate here

- **Byte stability of saved Markdown.** Run a round-trip corpus with Spanish prose and edge cases.
- **Write integrity around agent runs.** Hash the tree before and after, allowing the author's own saves.
- **External edits.** Compare the hash before saving.
- **Index rebuild equality.**
- **The agent spawn contract.** Snapshot the arguments and the environment allowlist.
- **The MCP surface.** Check the allowlist, the token, and the Origin and Host headers.

The tests each one needs are in `gdd/context/integrations-findings.md`.

## CI

GitHub Actions on `macos-latest` (macOS 26 arm64; free for public repositories). The image has Rust and Xcode, but Node only up to 24 and no pnpm, so install both. Pin actions to commit SHAs or use the workflow lockfile; zizmor checks the workflows.
