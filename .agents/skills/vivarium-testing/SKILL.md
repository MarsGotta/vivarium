---
name: vivarium-testing
description: Use when writing, reviewing or running Vivarium tests or gate checks, designing a fixture, choosing the rung for a scenario's test, or judging whether a change is covered. Load it with the GDD role skill you were launched with. Covers rungs, fixtures (Tidewater), invariants and doubles.
---

# Testing Vivarium

Vivarium is built with Gate-Driven Development. The checks are written from the sealed scenarios by an agent other than the builder, and the gates run them. This skill says **where** each test goes and **what** Vivarium always needs tested. Your GDD role skill decides who writes, changes and runs each check.

The gates are in `gdd/gates.yaml`, with their configs under `gdd/checks/`. The commands to run each kind of test, the stand-ins and the variables of a debug build are in `docs/development.md`. The gates `rust-tests` and `rules` run what `pnpm test` runs, without a build of the app: run it yourself before you propose a change.

## Where each test goes

| What decides the outcome | Rung | How |
|---|---|---|
| A rule in `crates/core` (parser and formatter, mentions, offsets, who knows what, norm rules, craft metrics, proposal apply, anchor resolution) | piece | Unit tests with `cargo test`, beside the code |
| Engine behavior across disk, git, SQLite, processes, sync or MCP | together | In `<domain>/api/tests`, or beside the module: real temp directories, a real temp git repository, a real SQLite file, a real MCP client against the server, and a fake agent process |
| The shape of the code: which domain may name which, one write path, a pure core | piece | Tests that read the source: `crates/engine/tests/architecture`, `crates/core/tests/purity.rs` and `layers-rules.test.mjs` |
| UI logic in plain TypeScript (`ui/src/rules`) | piece | A `*-rules.test.mjs` file in `tests/whole/journeys`, run by `node --test`, which imports the rules as they are |
| The phone's bridge | together | `crates/mobile/tests` |
| A screen of the phone, and the shared editor inside its page | together | Jest in `mobile/__tests__` |
| What the author sees on the Mac, and what the file ends up holding | whole | `node --test` with WebdriverIO on a debug build, seeded with a temp author folder (`tests/whole/support/app.mjs`). There are no component tests, and IPC is never mocked |

Most tests sit at the bottom. A journey is written only when its own scenario needs the built app. A unit test that names the rule it checks beats a journey that fails for one of ten reasons.

## Fixtures

- **The sample work is *Tidewater*,** the fictional serialized novel of the spec, in `fixtures/`. `tidewater-space` is the plain one; the others each bring what their case needs (roots, outline, timeline, canon, a phone's space). Pick the folder your case needs, or add one.
- **A synthetic pre-migration *Tidewater*** reproduces the author's current folder shape, with invented text only:
  - `bible/` with profiles and a Relationships section;
  - `manuscript/`, the tone and `skills/`;
  - `redes/` and `marca/`, which must stay untouched.
- **Never use the author's real material.** Never copy, quote or paraphrase the author's real folder, prose, pen name or published work into the repository, fixtures, logs or reports. Never use real people or real works. If the real format is unclear, ask the person to describe it.
- **The Spanish round-trip corpus** holds the cases known to break Markdown tools:
  - paragraphs starting «No.», «Ya.», «Sí.» or «Y)»;
  - em-dash dialogue and «» quotes;
  - `R&D`, `<etiqueta-x>` and `snake_case` in prose;
  - footnotes, hard-wrapped lines and double hard breaks;
  - escaped markers, four-backtick fences and a `* * *` scene break;
  - the same words in NFC and NFD forms, and a root name inside a longer word;
  - CRLF line endings, a missing final newline and a byte-order mark;
  - a very long manuscript, for performance.
- **A small non-fiction sample,** the bread guide of `fixtures/pan-de-casa-space`, in the kit «Libre», exercises generic mechanisms, so that mentions, links, versions and comments are not shaped around fiction by accident.
- **Fixtures are copied into a temp directory before each test.** A test never edits a fixture in place.

## Invariants that always need tests

Each one protects a principle from `vivarium-domain`. An invariant enters through a brief: when a change touches its area, the brief carries it as a scenario, or the plan adds a gate that cites it, and the checks role seals its test. If a brief touches the area without one, the checks role lists it under `MISSING:` and the reviewer cites it. The builder never adds it on its own.

1. **Byte stability.** Opening and saving with no edit leaves every fixture byte-identical and git clean. Parsing, serializing and parsing again gives the same document. Serializing is idempotent, and plain text is preserved. Front matter bytes survive any prose edit. A block the editor cannot model keeps its bytes.
2. **Write integrity.** Every file outside `.vivarium/` and `.git/` that changed during an agent run or an MCP call matches a hash the `store` recorded. The author saving during a fake agent run raises nothing; a write by the fake agent is reported.
3. **External edits are never lost.** Change the file between the read and the save: the save reports a conflict and writes nothing. When the author then keeps one version, the other is first kept as a version. A save made by Vivarium itself raises no "changed outside" notice.
4. **The index can be rebuilt.** Deleting `index.sqlite` and rebuilding gives identical query results and an identical graph export, and loses none of the facts kept in files (dismissed mentions, the custom dictionary and the rest listed in `vivarium-domain`). After a burst of outside changes, the index equals a fresh full scan.
5. **Determinism.** Mentions, metrics, norm warnings and health findings are the same for the same input, with no model and no network.
6. **The author's text only changes on acceptance.** Rejecting a proposal changes no file outside `.vivarium/`; it appends one entry to `decisions.jsonl` and updates the comment's status. Autosave during an open AI draft leaves the branch file without the draft text.
7. **Claude credentials are never touched.** The spawn's arguments and environment match a snapshot:
   - the environment comes from the allowlist, with no `ANTHROPIC_*`, `CLAUDE_CODE_OAUTH_TOKEN` or `OPENAI_*`;
   - there are no write tools, and the MCP config is strict.

   The same holds for Codex: its own program keeps its session.
8. **Hostile folders stay inert.** A works folder carrying its own `.claude/settings.json` hooks or `.mcp.json` servers runs none of them.
9. **The MCP surface is an allowlist.** The tool list equals the allowlist. A request without the token gets 401, and a foreign `Origin` or `Host` is refused. A path outside the work, a `..` or a symlink leaving it is refused.
10. **Calm holds.** No screen renders counters, streaks, goals or overdue states. This is checked in the journeys of the screens that show dates and metrics.
11. **Migration can be undone.** It saves a version first, leaves `redes/` and `marca/` byte-identical, resumes after an interruption, and can return to the version from before (E10, E11).
12. **Comments detach rather than move.** Deleting the anchored sentence, or leaving a quote that appears twice without its context, moves the comment to the detached section with its original quote (E40).

## Doubles

- **Use doubles only for what lies outside the process and cannot run in tests:**
  - the AI agents and GitHub: fakes that speak their protocol (`tests/whole/support/fake-*.mjs`);
  - macOS voices and dictation: a small trait with a fake;
  - the clock: injected, so tests control time;
  - the system's spellchecker.
- **Never mock the filesystem, git, SQLite or the engine's own modules.** Use the real thing in a temp directory.
- **No test calls a real model or the network.** Smoke tests against the real `claude` and `codex` binaries are run by hand, with the product owner's yes, and are not part of the gates.

## Looking at the interface while you work

These tools serve exploration, debugging and review: an agent checking what a screen really shows. They are not gates, and they do not replace the tests above.

- **The real app runs in WKWebView (WebKit),** which speaks no Chrome DevTools protocol. Chrome-based tools cannot attach to the Vivarium window.
- **To look at and click through the UI, use the Playwright MCP with the WebKit browser.** Serve the Angular app with `ng serve`, with the engine replaced by a `mockIPC` you write for the session, fed with fixture data such as *Tidewater*. WebKit is the closest automatable engine to WKWebView. Use it for screenshots, keyboard paths, focus, layout and contrast in both themes.
- **To drive the real app,** with the real engine and a seeded author folder, write a short script on `tests/whole/support/app.mjs`, which opens a debug build out of sight. The start gate uses the same route. Never point it at the author's real folder.
- **Use chrome-devtools-mcp only to profile,** on the same `ng serve` setup in Chrome. It is for performance traces on long manuscripts, heap snapshots when a leak is suspected, and a Lighthouse or accessibility second opinion. Its rendering is Chrome's, not WebKit's, so a visual or behavioral finding there must be confirmed in WebKit before it counts.
- **Do not use tools that open a debug bridge inside the app** outside the WebDriver plugin, which is debug-only and never ships.

## Gates that inline marks cannot lower

Builders never add marks that silence a gate (`vivarium-engine`, `vivarium-ui`). The form gate is sealed so that those marks cannot lower it:

- ESLint runs with `--no-inline-config`;
- Clippy uses `-F` instead of `-D` for the size lint. The other lints can still be silenced by an attribute, so reviewers look for it.

## Writing tests that help

- **Name the rule, not the method:** `save_keeps_unchanged_paragraph_bytes`, not `test_save_2`. When a test fails, its output should point to the broken rule.
- **One reason to fail per test.** Assert on the outcome the scenario names, read where the scenario says it shows.
- **No sleeps.** Wait for an event or poll a condition with a deadline.
- **A bug that was fixed keeps its case** as a plain test.
- **A test that passes with the feature removed is not a test.** Check it fails first when you can.
