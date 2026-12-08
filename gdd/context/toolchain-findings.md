---
source: Research synthesis written for this repository from the dated tool-*.md copies in gdd/sources/
date: 2026-12-08
scope: build, check and test toolchain for Vivarium (Tauri 2, Rust workspace, Vite + TypeScript UI with Kimen and TipTap), macOS only, GitHub Actions
---

# Toolchain findings for the GDD plan

How to read this file:

- **[S: file]** means the statement comes from the saved, dated source `gdd/sources/<file>`.
- **[P]** means it is my own proposal or inference. Nothing marked [P] has been run.
- **[U]** means uncertain: it needs a trial before a gate is sealed on it.

Versions are the registry or release state on 2026-12-08. No tool was installed in the project and nothing was run against it. Every command below is a proposal for the form a gate could use [P], even where the flags themselves come from a source. Each command calls the tool directly with a named config, following the recipe's "call the runner with its config" rule. `pnpm exec` stands for "run the locally pinned binary". If npm is chosen instead, replace it with `npx`.

## 1. Tools

| Tool | Version (date) | License | Maintained? | Gate command form [P] | Source |
|---|---|---|---|---|---|
| Rust toolchain | 1.100.1 (manifest 2026-11-27) | not recorded in a saved source | yes, regular stable releases | pin in `rust-toolchain.toml`: `[toolchain] channel = "1.100.1"`, `components = ["rustfmt", "clippy"]`, `profile = "minimal"` | tool-rust-stable.md, tool-rustup-toolchain-file.md |
| rustfmt | 1.11.0 (ships with 1.100.1) | not recorded | yes | `cargo fmt --all -- --check --config-path gdd/checks/rustfmt.toml` | tool-rustfmt.md, tool-rustfmt-cli.md |
| Clippy | 0.1.100 (ships with 1.100.1) | not recorded | yes | `CLIPPY_CONF_DIR="$PWD/gdd/checks" cargo clippy --workspace --all-targets --locked -- -D warnings -D clippy::too_many_lines -D unreachable_pub` with `too-many-lines-threshold = 50` in `gdd/checks/clippy.toml` | tool-clippy-configuration.md, tool-clippy-lint-configuration.md, tool-clippy-too-many-lines*.md, tool-rustc-unreachable-pub.md |
| lizard (cyclomatic complexity for Rust) | 1.26.1 (PyPI 2026-11-16) | MIT per PyPI (GitHub: NOASSERTION) | yes, several releases in Nov 2026 | `lizard -l rust -C 10 -w crates src-tauri/src` (thresholds live in the sealed command because lizard has no config file) | tool-lizard-readme.md, tool-lizard-cli.md, tool-registry-pypi-lizard.md |
| cargo-nextest | 0.9.152 (2026-11-13) | Apache-2.0 OR MIT | yes, frequent releases | `cargo nextest run --workspace --locked --config-file gdd/checks/nextest.toml --profile gdd`, with `[profile.gdd.junit] path = "junit.xml"` | tool-cargo-nextest-*.md, tool-registry-crates-io.md |
| cargo-deny | 0.22.3 (2026-12-03) | MIT OR Apache-2.0 | yes, weekly releases | `cargo deny --manifest-path Cargo.toml --config gdd/checks/deny.toml --locked check advisories bans licenses sources` (`--config` goes before `check`) | tool-cargo-deny-common.md, tool-cargo-deny-main-rs.md, tool-cargo-deny-bans.md, tool-cargo-deny-licenses.md |
| cargo-mutants | 27.1.0 (2026-06-02) | MIT | yes, slower cadence (last release June; repo active Oct 2026) | `cargo mutants --config gdd/checks/mutants.toml --test-tool nextest --in-diff <diff>` or `--file <glob>` | tool-cargo-mutants-*.md, tool-releases-github.md |
| proptest | 1.12.0 (2026-10-10) | MIT OR Apache-2.0 | "passive maintenance" (README) | library; runs inside the nextest gate | tool-proptest.md |
| insta / cargo-insta | 1.49.0 (2026-10-03) | Apache-2.0 | yes | library; run under nextest with `INSTA_UPDATE=no` set in the gate's environment | tool-insta.md |
| cargo-modules | 0.28.0 (2026-10-18), MSRV 1.98 | MPL-2.0 | yes | `cargo modules dependencies --manifest-path crates/engine/Cargo.toml --lib --acyclic --no-externs --no-sysroot --no-fns --no-traits --no-types` [U] | tool-cargo-modules.md |
| Node.js | 26.14.0, "Lithium", Active LTS since 2026-10-28, EOL 2029-04-30 | not recorded | yes | pin `26.14.0` in CI with `actions/setup-node` | tool-node-release-schedule.md, tool-node-dist-index.md |
| pnpm | 12.26.0 (2026-12-02) | MIT | yes | `pnpm install --frozen-lockfile`, then `pnpm exec <bin> ...` | tool-pnpm-*.md, tool-registry-npm.md |
| TypeScript | pin **6.0.3** (2026-04-16); latest is 7.0.2 (2026-07-08), which has no API | Apache-2.0 | yes | `pnpm exec tsc --project gdd/checks/tsconfig.json --noEmit` | tool-typescript-7-announcement.md, tool-registry-npm.md |
| ESLint | 10.16.0 (2026-11-27) | MIT | yes | `pnpm exec eslint --config gdd/checks/eslint.config.js --max-warnings 0 ui`, with `complexity: ["error", {max: 10}]` and `max-lines-per-function: ["error", {max: 50, skipBlankLines: true, skipComments: true}]` | tool-eslint-*.md |
| typescript-eslint | 8.75.0 (2026-12-07) | MIT | yes | inside the ESLint config; name the gate's tsconfig in `parserOptions.project` | tool-typescript-eslint-*.md, tool-registry-npm.md |
| dependency-cruiser | 18.9.0 (2026-11-22) | MIT | yes | `pnpm exec depcruise --config gdd/checks/dependency-cruiser.cjs --output-type err ui` | tool-dependency-cruiser-*.md |
| Vitest (+ `@vitest/browser-playwright`, Playwright 1.65.2) | 5.1.2 (2026-11-25) | MIT (Playwright Apache-2.0) | yes | `pnpm exec vitest run --config gdd/checks/vitest.config.ts --reporter=default --reporter=junit --outputFile.junit=vitest-junit.xml` | tool-vitest-*.md, tool-registry-npm.md |
| jsdom / happy-dom | 31.0.1 / 21.0.4 | MIT | yes | as the Vitest `environment` of the node project only | tool-vitest-environment.md, tool-registry-npm.md |
| StrykerJS (+ vitest-runner) | 10.1.1 (2026-10-23) | Apache-2.0 | yes | `pnpm exec stryker run gdd/checks/stryker.config.json --testFiles '<touched,...>'` | tool-stryker-*.md |
| Tauri (crate, CLI, `@tauri-apps/api`) | 2.13.0 (2026-11-28), MSRV 1.92 | Apache-2.0 OR MIT | yes | `pnpm exec tauri build --debug` for the start gate build | tool-tauri-release-2-13-0.md, tool-registry-crates-io.md, tool-registry-npm.md |
| `tauri::test` (mock runtime) | feature `test` of tauri 2.13.0 | as Tauri | documented as "unstable" | dev-dependency `tauri = { version = "2.13", features = ["test"] }`; tests run in the nextest gate | tool-tauri-test-module.md, tool-tauri-cargo-features.md, tool-tauri-calling-rust.md |
| `@tauri-apps/api/mocks` (`mockIPC`) | 2.13.0 | as Tauri | yes | used inside Vitest tests | tool-tauri-mocking.md |
| WebdriverIO + `@wdio/tauri-service` + `tauri-plugin-wdio-webdriver` | service 1.5.1 (2026-10-24), peer `webdriverio ^9` so `@wdio/cli`/`webdriverio` 9.33.1; plugins 1.5.1; 2.0.0-next.1 is pre-release | MIT (plugin-wdio: MIT OR Apache-2.0) | yes, maintained under the WebdriverIO org; Tauri docs recommend it | `pnpm exec wdio run gdd/checks/wdio.start.conf.ts` | tool-tauri-webdriver.md, tool-wdio-tauri-*.md, tool-wdio-ci-matrix.md |
| tauri-driver | 2.2.0 (2026-11-28) | Apache-2.0 OR MIT | yes | not usable on macOS | tool-tauri-webdriver-manual.md |
| Gitleaks | 8.30.1 (2026-03-21) | MIT | **feature complete, security patches only** | `gitleaks git --config gdd/checks/gitleaks.toml --log-opts="<base>..HEAD" .` | tool-gitleaks.md, tool-releases-github.md |
| Betterleaks (successor by the Gitleaks authors) | 1.10.1 (2026-11-12); 2.0.0-rc.18 | MIT | yes, active | `betterleaks git --config gdd/checks/betterleaks.toml .` [U: flag names checked only in the v1 README] | tool-betterleaks.md, tool-betterleaks-v1.md |
| OSV-Scanner | 2.7.1 (2026-11-09) | Apache-2.0 | yes, monthly releases | `osv-scanner scan source --config gdd/checks/osv-scanner.toml --lockfile Cargo.lock --lockfile pnpm-lock.yaml` | tool-osv-scanner-*.md, tool-osv-scalibr-issue-2351.md |
| zizmor | 1.33.1 (2026-11-22) | MIT | yes | `zizmor --config gdd/checks/zizmor.yml .github/workflows` | tool-zizmor-*.md |
| GitHub workflow lockfile | GA 2026-10-28 (per zizmor docs) | n/a | GitHub feature | `.github/workflows/actions.lock`, made with `gh actions-lock` | tool-gha-workflow-lockfiles.md, tool-zizmor-usage.md |
| GitHub-hosted runner | `macos-latest` = macOS 26 arm64 (image 20261130) | n/a | yes | `runs-on: macos-latest` (or pin `macos-26`) | tool-gha-runner-images.md, tool-gha-macos-26-arm64.md, tool-gha-billing.md |

Other versions recorded but not studied further: Vite 8.4.2, Lit 3.3.3 (BSD-3-Clause), React 19.3.1, `@kimen/elements`, `@kimen/tokens` and `@kimen/react` 0.10.0 (Apache-2.0, published 2026-12-08), TipTap `@tiptap/core` 3.35.2 (MIT), `eslint-plugin-boundaries` 7.4.5, actionlint 1.7.12, pinact 5.0.2, `@crabnebula/tauri-driver` 2.0.9 [S: tool-registry-npm.md, tool-releases-github.md].

## 2. The proposed floor

### Form gate, Rust [P]

1. Format: `cargo fmt --all -- --check --config-path gdd/checks/rustfmt.toml`. `--check` exits 1 when formatting would change something [S: tool-rustfmt.md], and `--config-path` points at the gate's file [S: tool-rustfmt-cli.md].
2. Lint and function length: the Clippy command from the table. Passing the rustc lint `-D unreachable_pub` after `--` is my assumption [P]. `CLIPPY_CONF_DIR` takes precedence over the manifest directory and the cwd, so the gate's `clippy.toml` wins over any product file [S: tool-clippy-configuration.md]. `too_many_lines` is in `pedantic`, so it must be denied explicitly. Its default is 100 [S: tool-clippy-too-many-lines.md, tool-clippy-lint-configuration.md]. Its count skips blank lines, comment-only lines and closures, which matches ESLint's `skipBlankLines`/`skipComments` [S: tool-clippy-too-many-lines-impl.md]. `unreachable_pub` flags `pub` items that cannot be reached from outside the crate and points to `pub(crate)`, which matches the "small public API" architecture rule [S: tool-rustc-unreachable-pub.md].
3. Complexity ≤ 10: **Clippy has no cyclomatic complexity lint.** `cognitive_complexity` sits in `restriction`, and its own docs say "We used to think it measured how hard a method is to understand" and recommend `too_many_lines` or `excessive_nesting` instead [S: tool-clippy-cognitive-complexity.md]. My proposal is lizard with `-C 10`. It counts CCN per function, supports Rust, and exits non-zero on warnings [S: tool-lizard-readme.md, tool-lizard-cli.md]. Trial it on match-heavy Rust and on `?` chains before sealing [U]. If the team wants a single tool, the fallback is `-D clippy::cognitive_complexity` with `cognitive-complexity-threshold = 10`, accepting that it measures a different, self-disowned metric [P].
4. Boundaries between crates:
   - The compiler already rejects imports of private items, and Cargo rejects cyclic crate dependencies [P, general Rust knowledge, no saved source].
   - Rule 1 ("core names nothing from an outer ring") can be checked with `cargo deny --manifest-path crates/core/Cargo.toml --config gdd/checks/deny-core.toml --exclude-dev --locked check bans`. The config would hold `deny = [{ crate = "tauri" }, { crate = "tokio" }, { crate = "rusqlite" }, { crate = "git2" }, { crate = "notify" }]`. A member manifest makes that crate the only graph root [S: tool-cargo-deny-common.md, `--workspace` paragraph]. Do the same for `crates/engine` with `tauri` banned [P].
   - `wrappers` only allows named crates to depend directly on a banned crate and denies every transitive use [S: tool-cargo-deny-bans.md]. Banning `tokio` that way would also hit `tauri → tokio`, so prefer per-crate roots over `wrappers` [P].
   - Module cycles inside a crate: `cargo modules dependencies ... --acyclic` "will search for cycles … and return an error" [S: tool-cargo-modules.md]. Its runtime and output on this workspace are untested [U].

### Form gate, TypeScript [P]

1. Types: `pnpm exec tsc --project gdd/checks/tsconfig.json --noEmit` on **TypeScript 6.0.3**. typescript-eslint 8.75.0 declares `typescript >=4.8.4 <6.1.0`, and dependency-cruiser 18.9.0 declares `>=2.0.0 <7.0.0||>=7.1.0 <8.0.0`, so both exclude 7.0.x [S: tool-registry-npm.md]. The TS 7.0 post says 7.0 "does not ship with an API" and recommends running 6.0 alongside for tools such as typescript-eslint [S: tool-typescript-7-announcement.md].
2. Lint: the ESLint command from the table, with both limits written in `gdd/checks/eslint.config.js`. The defaults are 20 for `complexity` and 50 for `max-lines-per-function` [S: tool-eslint-complexity.md, tool-eslint-max-lines-per-function.md]. ESLint 10 has removed eslintrc and now looks up `eslint.config.*` from each linted file's directory, so the gate must pass `--config` [S: tool-eslint-v10-migration.md].
3. Boundaries: dependency-cruiser rules that let feature folders be entered only through `index.ts` and forbid `@tauri-apps/plugin-fs` under `ui/`, from the architecture red flags [P]. Its exit code is the number of `error` violations [S: tool-dependency-cruiser-cli.md]. The TypeScript compiler must be installed beside it, or it falls back to the JS parser and misses deeper dependencies [S: tool-dependency-cruiser-faq.md]. The registry also lists a `depcruise-baseline` binary that could serve `debt: compare` [S: tool-registry-npm.md; usage not read, U].

### Start gate (whole) on macOS [P, built on S]

- **What the docs say today:** driving `tauri-driver` directly works on Windows and Linux only, "as macOS has no WKWebView driver tool available". The recommended route is WebdriverIO with `@wdio/tauri-service`, which "works on Windows, Linux, and macOS" through an embedded WebDriver server inside the app [S: tool-tauri-webdriver.md, tool-tauri-webdriver-manual.md, tool-tauri-tests-overview.md]. On macOS the service auto-detects the `embedded` provider. Its only other option is CrabNebula, which needs a paid `CN_API_KEY` [S: tool-wdio-tauri-platform-support.md, tool-wdio-tauri-service.md].
- **Shape:**
  - Add `tauri-plugin-wdio-webdriver = "1"` to `vivarium-app` and register it under `#[cfg(debug_assertions)]` [S: tool-wdio-tauri-plugin-webdriver.md, tool-wdio-tauri-troubleshooting.md].
  - Build with `pnpm exec tauri build --debug`.
  - Run `pnpm exec wdio run gdd/checks/wdio.start.conf.ts` with `@wdio/tauri-service` 1.5.1 and WebdriverIO 9.33.1 [S: tool-wdio-tauri-quick-start.md, tool-registry-npm.md].
  - The spec seeds a temporary author folder with one known Markdown record and launches the app on it. It then waits for the UI to show a value read from that file through engine → command → UI. It must not call `browser.tauri.mock`, which would bypass the real data path [P]. The app needs a way to be pointed at a folder at start (an env var or argument). That is product work for the first change [P].
- **Limits:**
  - (a) The gate tests a **debug** build, not the shipped bundle, because the WebDriver plugin is registered only in debug builds unless a feature flag is used [S: tool-wdio-tauri-platform-support.md, tool-wdio-tauri-plugin-webdriver.md, tool-wdio-tauri-quick-start-next.md].
  - (b) The plugin exposes automation over HTTP and must never ship [S: tool-wdio-tauri-plugin-webdriver.md].
  - (c) The plugin is a fork of a community plugin, maintained by the WebdriverIO org, not by Tauri [S: tool-wdio-tauri-plugin-webdriver.md].
  - (d) The stable service pairs with WebdriverIO 9. WebdriverIO 10 support is only in 2.0.0-next [S: tool-registry-npm.md].
  - (e) Evidence that it runs on `macos-latest`: the WebdriverIO repo's own CI runs the Tauri E2E suite, including the embedded provider, on `macos-latest` [S: tool-wdio-ci-matrix.md, tool-wdio-tauri-ci-workflow.md]. That step is marked `continue-on-error` and its outcome is aggregated later, so treat it as indicative [U].
  - (f) If the embedded route fails, the fallback is a `together` check: `tauri::test::mock_builder` + `get_ipc_response` against a real temp folder. It exercises the real Rust data path but no webview, so it is not a `whole` check [S: tool-tauri-test-module.md; P].
- **CI runner:**
  - `macos-latest` is macOS 26 arm64. Standard runners are free in public repositories, and larger (`-xlarge`) runners are billed [S: tool-gha-runner-images.md, tool-gha-billing.md].
  - The image has Rust 1.100.1, Clippy, Rustfmt, Xcode 26.6 (default) and Node 24.22.3, with only 22 and 24 in the tool cache. pnpm is not listed [S: tool-gha-macos-26-arm64.md]. So the workflow installs Node 26.14.0 and a pinned pnpm, and `rust-toolchain.toml` selects 1.100.1 [P].
  - Tauri on macOS needs Xcode or the Command Line Tools [S: tool-tauri-prerequisites.md].
  - Tauri's own CI page shows only Linux (xvfb) and Windows for `tauri-driver` [S: tool-tauri-webdriver-ci.md].

## 3. What can select by changed files

- **Vitest:**
  - `vitest related --run <src files>` follows static imports only [S: tool-vitest-cli.md].
  - `vitest run --changed <since>` [S: tool-vitest-cli-options.md].
  - `vitest list --filesOnly --changed <since>`, which in v5 parses test files statically [S: tool-vitest-cli.md].
- **ESLint:** takes file arguments. Add `--no-warn-ignored` when passing touched files with `--max-warnings 0`. With no patterns it lints `.` unless given `--pass-on-no-patterns` [S: tool-eslint-cli.md].
- **dependency-cruiser:** `--affected <rev>` keeps changed modules plus everything that reaches them [S: tool-dependency-cruiser-cli.md].
- **tsc:** project scope only, per the recipe.
- **cargo-nextest:** cannot select by file. Filtersets select by package and reverse dependency, e.g. `-E 'rdeps(vivarium-core)'` [S: tool-cargo-nextest-filtersets.md]. A tracked launcher would map changed paths to workspace packages [P]. A run with no tests fails by default (exit 4) [S: tool-cargo-nextest-running.md].
- **cargo-mutants:** `--in-diff <file>` covers changed code regions only. A diff that touches only tests produces no mutants [S: tool-cargo-mutants-in-diff.md]. `--file/-f <glob>` is repeatable and, when given, overrides `examine_globs` in the config [S: tool-cargo-mutants-files.md].
- **StrykerJS:**
  - `mutate` accepts `file:startLine-endLine` ranges [S: tool-stryker-configuration.md].
  - `--testFiles` limits the tests that run [S: tool-stryker-configuration.md].
  - `vitest.related` (default true) runs only tests related to the mutated files [S: tool-stryker-vitest-runner.md].
- **Gitleaks:** `git --log-opts` scans a commit range [S: tool-gitleaks.md].
- **Whole-repository only:** cargo-deny, OSV-Scanner, zizmor and Clippy (Clippy at most per crate with `-p` [P]).

## 4. Mutation testing options

- **Rust: cargo-mutants 27.1.0.**
  - `--test-tool nextest` or `test_tool = "nextest"` [S: tool-cargo-mutants-nextest.md]. nextest does not run doctests, so behavior covered only by doctests shows as missed [S: same file].
  - Exit 2 means missed mutants and 4 means the baseline already fails [S: tool-cargo-mutants-exit-codes.md].
  - For the recipe's `mutates: touched-tests`, a launcher maps each touched test path to what it exercises [P]:
    - an inline `#[cfg(test)]` module → `--file <that file>`;
    - `crates/<x>/tests/*.rs` → `--package <x>`, using the package rules in [S: tool-cargo-mutants-workspaces.md].
  - Add `--in-diff` for changed production code.
  - `run_whole`: `cargo mutants --config gdd/checks/mutants.toml --test-tool nextest --workspace` at night [P].
- **TypeScript: StrykerJS 10.1.1 with the Vitest runner.**
  - **Browser Mode is not supported** by the runner [S: tool-stryker-vitest-runner.md].
  - Mutation therefore only covers Vitest tests in the node, jsdom or happy-dom environments. Keep the rules in plain TS modules tested in node, and keep a separate `browser` Vitest project for component behavior that mutation does not see [P]. This is the same split Kimen uses for its own code [S: tool-kimen-elements-testing.md].
  - `npx stryker run <config> --testFiles ...` follows the recipe. `--incremental` with a named `incrementalFile` suits the nightly run [S: tool-stryker-configuration.md].

## 5. Framework choice: what it implies for testing only

- **Common to both options:**
  - Kimen elements are Stencil web components with Shadow DOM, registered through `customElements` [S: tool-kimen-elements.md].
  - Kimen tests every component behavior in a real browser (Vitest + Playwright) and runs only pure logic in node, with "no simulated DOM" [S: tool-kimen-elements-testing.md].
  - Vitest warns that jsdom and happy-dom "only simulate a browser environment" [S: tool-vitest-why-browser.md]. Both points favour Vitest Browser Mode for component tests. The Playwright provider offers `webkit`, the engine family closest to WKWebView [S: tool-vitest-browser-mode.md; closeness is P].
  - TipTap's behavior under jsdom was not checked [U]. Plan editor tests in browser mode [P].
- **Vanilla or Lit:** render with the community package `vitest-browser-lit` or plain DOM [S: tool-vitest-browser-mode.md]. Lint plugins for Lit were not researched [U].
- **React:**
  - `@kimen/react` 0.10.0 needs React 18 or 19 and `moduleResolution: "bundler"`.
  - Component props other than a few presentation props take effect only "after registration and the first client commit", and the Shadow DOM is created in the browser [S: tool-kimen-react.md]. A jsdom test of a wrapper therefore sees less than the user does [P].
  - `vitest-browser-react` is an official Vitest package [S: tool-vitest-browser-mode.md]. Add the recipe's `eslint-plugin-jsx-a11y`, configured for `Ki*` components; its versions were not checked [U].

## 6. Blockers and uncertainties

1. **TypeScript 7 vs the lint toolchain.** Pin 6.0.3 now and revisit at 7.1.
   - TS 7.1 exists as `7.1.1-rc` [S: tool-registry-npm.md].
   - typescript-eslint merged an experimental TS 7.1 backend on 2026-11-10 (PR #12803, read through the GitHub API, not saved), and the supported range is still `<6.1.0` [S: tool-typescript-eslint-issue-10940.md, tool-typescript-eslint-issue-13196.md].
2. **Gitleaks is feature complete** ("Future releases will be security patches only"), and its author now works on Betterleaks [S: tool-gitleaks.md]. Choose between stable-but-frozen Gitleaks 8.30.1 and active Betterleaks 1.10.1, whose v2 is still in release candidate [S: tool-betterleaks.md]. Betterleaks v1 only auto-loads a config found in the target with `--unsafe-auto-load-config` [S: tool-betterleaks-v1.md], so pass the config explicitly [P].
3. **OSV-Scanner and pnpm lockfiles.**
   - pnpm 11 and later may write a two-document `pnpm-lock.yaml` [S: tool-pnpm-lockfile.md]. OSV-Scanner used to read only the first document and report no findings [S: tool-osv-scanner-issue-3080.md].
   - The extractor fix (osv-scalibr #2385) was merged 2026-08-28, before OSV-Scanner 2.7.1 [S: tool-osv-scalibr-issue-2351.md]. Its inclusion in 2.7.1 is inferred, not confirmed in the release notes [U]. Prove it in the gate trial with a deliberately vulnerable pinned package [P].
   - OSV exits 128 when it finds no packages [S: tool-osv-scanner-output.md].
4. **The Rust complexity metric** needs a second tool (lizard) or acceptance of Clippy's cognitive complexity (section 2) [U].
5. **The macOS start gate** depends on a debug build and the WebdriverIO plugins (section 2, limits). Without them, macOS has no free `whole` route [S].
6. **New releases arrive late with pnpm.** pnpm's default `minimumReleaseAge` is 1440 minutes [S: tool-pnpm-supply-chain.md]. Kimen 0.10.0 was published on 2026-12-08 [S: tool-releases-github.md], so pnpm would not resolve it before 2026-12-09 [P inference]. Kimen is pre-1.0 and releases about weekly (0.9.0 on 12-02, 0.10.0 on 12-08) [S], so pin exact versions. pnpm also blocks dependency build scripts unless listed in `allowBuilds` (`strictDepBuilds` on by default) [S]. Whether Corepack is still the way to get pnpm on Node 26 was not verified [U].
7. **pnpm vs npm.** Tauri accepts either; npm is the default and pnpm is optional [S: tool-tauri-prerequisites.md]. pnpm brings the supply-chain defaults above, but it needs an install step on the macOS runner [S: tool-gha-macos-26-arm64.md]. Either way the gates call binaries directly [P].
8. **insta** defaults to `INSTA_UPDATE=auto`, which means `no` only "for CI environments" [S: tool-insta.md]. The gate should set `INSTA_UPDATE=no` itself, because a judgment copy might not look like CI [P].
9. **`tauri::test` is marked "This module is unstable"** [S: tool-tauri-test-module.md]. Commands to be tested with it must be generic over `R: Runtime` [S: tool-tauri-calling-rust.md].
10. **Action pinning.** zizmor's `unpinned-uses` requires SHA pins for all actions by default since v1.20.0 [S: tool-zizmor-unpinned-uses.md].
    - GitHub workflow lockfiles (`.github/workflows/actions.lock`, made with `gh actions-lock`) make in-file SHA pinning unnecessary, but they do not lock reusable workflows. zizmor's support for them is experimental [S: tool-gha-workflow-lockfiles.md, tool-zizmor-usage.md].
    - zizmor exits 11–14 depending on the highest finding level and 3 when it collects no inputs [S: tool-zizmor-usage.md].
11. **Runs that find nothing:**
    - nextest exits 4 when no tests run [S].
    - Vitest has a `--passWithNoTests` option ("Pass when no tests are found") [S: tool-vitest-cli-options.md], which implies it fails on no tests by default [P].
    - zizmor exits 3 with no inputs and OSV exits 128 with no packages [S].
    - ESLint with no patterns lints `.` [S].
    - lizard and cargo-modules behavior with empty input is unknown [U].

## 7. Sources and access notes

- All `tool-*.md` files were fetched on 2026-12-08 from the maintainers' repositories as raw files, or through the registry and GitHub APIs (authenticated `gh` after the anonymous GitHub API rate limit was hit).
- Two docs.github.com pages (workflow lockfiles, billing) were read with WebFetch, whose quotations are model-extracted. Re-read them before relying on exact wording.
- The TypeScript 7.0 post was read through the blog's WordPress JSON endpoint.
- Context7 (`/tauri-apps/tauri-docs`) was used for the Tauri mock runtime and agreed with the saved sources.
- No page failed to open.
- The `software-rag` server was not consulted, because this task is tool and version research, not engineering practice.
- PR #12803 (typescript-eslint) and the osv-scalibr #2385 merge date were read through the GitHub API. Only #2385 is recorded in a saved file.
