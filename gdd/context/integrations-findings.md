---
source: Synthesis of the ref-*.md files in gdd/sources/ (external integrations research for the v1 plan)
date: 2026-12-08
---

# Vivarium v1: external integrations, findings

This note looks at the eight external technologies v1 depends on. For each one it records the facts that constrain the design, the risks, and what a gate or test could check. Every fact under "Sourced facts" cites the `ref-*.md` file in `gdd/sources/` holding the dated excerpt it comes from. Everything under "Proposed gates/tests", and every line marked *inference*, is the researcher's own proposal or reading. Nothing here was installed or run inside the project. A few behaviours come from source code and issue reports, not reproductions; each section says which.

Likelihood and Impact are rated low, medium or high.

**Not legal advice.** Items 3 and 4 summarize published terms as read on 2026-12-08. Before any public release, confirm them with Anthropic and OpenAI, or with counsel.

## Threats to the v1 plan (summary)

| # | Threat | Likelihood | Impact | Where |
|---|---|---|---|---|
| T1 | **@tiptap/markdown is not byte-stable and can lose text.** It escapes `&`, `<`, `>`, `_`, `*`, `[`, `]`, `~` and backticks on every save (open issue #8471), and it rewrites emphasis, list, hr and break markers into its own canonical forms. Open bugs delete words at the start of sentences such as "Hi. there" (#8395), drop `<tag>`-like text and indented fences, and the package does not support front matter. This collides head-on with the spec's "Stable format" rule. | high | high | §2 |
| T2 | **Anthropic terms leave the `claude -p` route ambiguous.** The terms forbid third parties to "route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their users". They allow "an end user … signing in to the unmodified Claude Code binary with their own Claude subscription". Separately, "running Claude Code in your products" requires the Commercial Terms, and enforcement may come "without prior notice". | medium | high | §3 |
| T3 | **The Codex route is a preview on experimental plumbing.** Only "Eligible ChatGPT Plus and Pro users" are named. Plus users share one 5-hour quota with every other app. The app-server is `[experimental]` and "may change without notice". Unlike the Claude route, the SIWC flow makes Vivarium itself hold and refresh the OAuth tokens. | medium | high | §4 |
| T4 | **`claude -p` without `--bare` runs the works folder's own `.claude/settings.json` hooks and `.mcp.json` servers**, even in an untrusted folder, and `--bare` cannot use the subscription login. "Read-only" therefore has to be built from explicit flags. | medium | high | §3 |
| T5 | **The watcher can miss or coalesce events** (FSEvents events are "advisory", and renames cannot be paired). Without an on-disk hash check before each save, the app can overwrite an external edit. | medium | high | §6 |
| T6 | **rmcp's HTTP server does not validate `Origin` by default**, although the MCP spec says servers MUST. Any local process can reach a loopback server that requires no token. | medium | high | §5 |
| T7 | **Parakeet v3 has no true streaming and no way to force the language.** Dictation text appears per pause or VAD chunk. NVIDIA supports the model only on NVIDIA GPUs and Linux, so every Mac runtime is a third-party conversion. | high | medium | §7 |
| T8 | **tauri-plugin-tts cannot pause, resume or report the range being spoken on macOS**, so the spec's "highlights the sentence being read" needs a custom objc2 bridge. WKWebView's built-in spellcheck cannot be read or taught root names. | high | medium | §8 |

No dependency is unmaintained. The one exception is the community `tiptap-markdown` package, which its author has deprecated (§2). Every chosen dependency is pre-1.0 or changes fast: rmcp 3.x had three majors in five months, the Codex CLI is at 0.174, rusqlite at 0.43, and Claude Code releases several times a week. Version pinning plus contract tests is the common protection.

## Cross-cutting observations (researcher's reading)

- **One write path, verified from outside.** Neither CLI's "read-only" mode prevents every write. Claude always runs reads and the read-only Bash set, and Codex sandboxes only shell commands, not MCP tools. The protection that holds for both is a *write-integrity gate*: hash the works tree (or run `git status --porcelain`) before and after every agent run, and fail on any change that did not come through the engine's proposal-apply path (§3, §4).
- **One MCP transport serves both CLIs: Streamable HTTP on loopback with a bearer token.** Claude Code accepts `type: "http"` (alias `streamable-http`) with `headers` (ref-claude-mcp.md). Codex accepts `url` with `bearer_token_env_var` or `http_headers` (ref-codex-mcp.md). rmcp ships a Streamable HTTP server as a Tower service (ref-rmcp-readme.md). Over stdio, each CLI would spawn its own process, which needs a bridge binary to reach the running engine (ref-mcp-spec-stdio.md).
  - Caveat: Claude Code expands some credential-looking variable names to empty in remote `headers` ("such as … `NPM_TOKEN`"), and it is not stated whether expansion applies to `--mcp-config` files (ref-claude-mcp.md). Writing the per-run token literally into a 0600 per-run config file avoids depending on either point.
- **Byte stability is a chain.** Editor serialization (§2), then front matter preservation (§1), then the save and the echo through the watcher (§6), then git. Each link needs its own gate. The cheapest strong gate sits at the end of the chain: "open and save with no edit leaves every fixture file byte-identical and git clean".
- **The text-offset model is shared.** Spellcheck (NSRange, UTF-16), speech markers (UTF-16), Rust (UTF-8) and ProseMirror positions all have to map onto each other. One offset-mapping module with a property test serves §2, §7 and §8.

---

## 1. OKF (Open Knowledge Format) 0.3

**Status:** spec "Version 0.3". Repo Apache-2.0, 2 contributors, last push 2026-11-18, **no releases or tags**. The "(draft)" label and the RFC 2119 sentence were removed on 2026-11-18. (ref-okf-repo.md)

### Sourced facts
- **What a concept is.** A concept is a `.md` file, not one of the reserved names, whose front matter has a non-empty `type`. A `.md` file without `type` is not a concept and is skipped. Paths starting with a dot (`.vivarium/`, `.git/`) "are not part of the bundle". Symlinks pointing outside the root are not followed. (§3.2, ref-okf-spec-0.3.md)
- **`type`** is "the only key that is always required". There is no central registry, and consumers MUST accept unknown types. (§4.1, ref-okf-spec-0.3.md)
- **Front matter.** The file MUST start with exactly `---`. It is parsed with the YAML 1.2 core schema and duplicate keys are not allowed. Values that look like numbers or booleans SHOULD be quoted. "A producer that modifies an existing file SHOULD NOT re-serialize values that it did not change." (§4, ref-okf-spec-0.3.md)
- **Extension keys.** Consumers MUST NOT reject unknown keys. "A producer that modifies an existing file MUST keep the keys that it does not know." OKF will never define `x-` keys, and extensions SHOULD be named `x-<producer>-<name>`. (§4.1, ref-okf-spec-0.3.md)
- **Body.** The body is CommonMark plus GFM tables plus `[^label]` footnotes, and "Producers SHOULD NOT depend on other extensions". A claim is attributed to a source with a footnote whose label is a `sources[].id`. (§4.2, §5.1, ref-okf-spec-0.3.md)
- **`sources[]`.** Each entry REQUIRES `resource`. Optional fields are `id`, `title`, `author`, `usage_count` and `last_modified`, with `usage_window` as a sibling key. (§5.1, ref-okf-spec-0.3.md)
- **`generated` and `verified`.** `generated: {by, at}` requires `by`. `at` is the last meaningful change; trivial edits do not bump it. `verified` is a list of `{by, at}` entries, both required. The trust tier counts only events with `at >= generated.at`, and only `human:` actors give "human-reviewed". (§5.2, §5.3, §7, ref-okf-spec-0.3.md)
- **Status and freshness.**
  - `status` is `draft | stable | deprecated`. Absent means `stable`; an unknown value does not mean stable.
  - `superseded_by` holds one path and only means something together with `deprecated`. To rename or move a concept, keep a deprecated stub at the old path.
  - `stale_after` is an RFC 3339 instant. A value that cannot be parsed MUST NOT be treated as fresh.
  - (§5.4, §5.5, ref-okf-spec-0.3.md)
- **Links.** "Only `[text](target)` links (and reference-style links) are links. Other syntaxes, for example `[[wikilinks]]`, are not links in OKF." (ref-okf-spec-0.3.md)
  - Links are untyped directed edges, and broken links MUST be accepted.
  - A target with a scheme is a URL. A leading `/` resolves from the bundle root. Anything else resolves relative to the file. Targets outside the root are external and MUST NOT be read from disk. Targets are case-sensitive, with spaces percent-encoded. (§6)
  - Path fields that resolve to a concept (`superseded_by`, `sources[].resource` and others) are also edges (§6.2, §6.4). Typed relationships are deferred to "links, path fields, and extension keys" (§12.2).
- **Reserved names.** `index.md` and `log.md` are reserved at every level and producers MUST NOT use them for concepts. (§3.1, ref-okf-spec-0.3.md)
  - Only the root `index.md` may have front matter: `okf_version` (quoted), `title`, `description`, `license`. Tools that regenerate it MUST keep it. (§8)
  - `log.md` has no front matter and uses `## YYYY-MM-DD` headings, newest first. (§9)
- **Versioning.** Before 1.0, a minor version MAY break compatibility. 0.3 has two breaking changes from 0.2. (§12, §13.1, ref-okf-spec-0.3.md)
- **Reference validator.** `validate.py` has open bugs: it crashes on list keys (#32) and on non-UTF-8 input (#21), rejects actor ids that contain whitespace (#22), and misreads `## ` inside code fences in `log.md` (#27). (ref-okf-repo.md)

### Risks
- **Further breaking 0.x changes** from a young, two-person spec with no tag. Likelihood: medium. Impact: medium.
- **Front matter rewrites** that drop unknown or `x-` keys, or that reorder or re-quote values, violate the §4.1 MUST. Likelihood: medium. Impact: high.
- **Footnotes `[^id]` lost or escaped by the editor** (*inference* from TipTap's escaper, §2), which breaks per-claim attribution. Likelihood: high. Impact: high.
- **A renamed root breaks inbound links** unless the links are rewritten or a deprecated stub is left. Likelihood: high. Impact: medium.
- **Wikilinks or editor mention shortcodes** count as no edges for any other OKF consumer. Likelihood: medium. Impact: medium.
- **Relying on upstream `validate.py`** as a gate, given its known false results. Likelihood: medium. Impact: low.

### Proposed gates/tests (proposals)
- **Front matter round-trip.** Loading and saving every fixture root with no edit is byte-identical. Editing one key changes only that key's lines. Unknown, nested and `x-vivarium-*` keys survive, including keys nested inside `sources[]` and `verified`.
- **Conformance.**
  - Every root has a non-empty `type`.
  - `status` is one of draft, stable or deprecated.
  - `superseded_by` appears only with `deprecated` and resolves.
  - Timestamps parse as RFC 3339 or as a full date.
  - The root `index.md` has `okf_version: "0.3"` (quoted).
- **Links.** Edges come only from `[text](target)` links, reference-style links and path fields. A fixture containing `[[x]]` yields zero edges. Relative, `/`-rooted and percent-encoded forms resolve to the same target. Nothing outside the bundle is ever read.
- **Reserved names.** The engine never creates a concept at `index.md` or `log.md`, and nothing under `.vivarium/` is indexed.
- **Rename.** A rename leaves zero new broken links: either every inbound link is rewritten, or a deprecated stub with `superseded_by` is written.
- **Pinned spec.** Vendor SPEC.md with its commit SHA. A gate fails when upstream changes without a reviewed note. Use Vivarium's own Rust validator as the gate, with upstream `validate.py` advisory only.

### Unverified
- Whether a tagged 0.3 release is planned. No CHANGELOG file exists apart from §13 of the spec.

---

## 2. TipTap Markdown round-trip, decorations, comments

**Status:** `@tiptap/markdown` 3.35.2 (2026-12-07), MIT, published from the `release/v3` branch. The repo is very active. The docs tag the extension **beta**. (ref-tiptap-npm-versions.md, ref-tiptap-markdown-intro.md)

### Sourced facts
- **Early release.** "The markdown extension is a early release and can be subject to change or may have edge cases that may not be supported yet." The documented limitations are that comments are not supported and that a table cell holds one child node. (ref-tiptap-markdown-intro.md)
- **Pipeline.** Markdown goes through the MarkedJS lexer (`marked ^17.0.1`), then per-extension parse handlers, then TipTap JSON. The reverse direction uses each extension's `renderMarkdown`. (ref-tiptap-markdown-intro.md, ref-tiptap-markdown-source.md)
- **The serializer is canonical, not source-preserving.** Bold is always `**`, italic always `*`, a horizontal rule always `---`, a hard break always two spaces plus newline, bullets always `- `, and headings are always ATX. (ref-tiptap-markdown-source.md, ref-tiptap-markdown-basic-usage.md)
- **Escaping.** Every non-code text node is escaped with ``text.replace(/([\\`*_[\]~])/g, '\\$1')``, after `&`, `<` and `>` are turned into entities. Open issue #8471: "Every save changes the stored Markdown, even when the user did not touch that text." (ref-tiptap-markdown-source.md, ref-tiptap-markdown-issues.md)
- **Empty paragraphs.** In a run of empty paragraphs, every one after the first is serialized as `&nbsp;`. (ref-tiptap-markdown-manager-api.md)
- **Open loss or corruption issues** (all OPEN on 2026-12-08, ref-tiptap-markdown-issues.md):
  - #8395: a sentence starting with a word of one or two letters followed by `.` or `)` is parsed as an ordered list, and the word is deleted. The fix is merged to `main` but was reported not backported.
  - #8134 and #8718: escaped block markers lose their escapes.
  - #8136: soft line breaks become visible breaks.
  - #8478: consecutive hard breaks are lost.
  - #8623: `<pod-name>`-style text is dropped.
  - #8460: an indented fenced code block is dropped.
  - #8719: an empty paragraph is added between tables on every round trip.
  - #8316: a global `marked` singleton lets two editors corrupt each other.
  - #8836 and #8458: lexing is quadratic on an unclosed `*`.
- **Ordered-list markers.** The pattern accepts `\d+|[ivxlcdmIVXLCDM]+|[a-zA-Z]{1,2}`. (ref-tiptap-markdown-source.md)
- **No front matter support.** The maintainer, on #7152: "Currently we don't play to support YAML parsing or Frontmatter". (ref-tiptap-markdown-issues.md)
- **Mentions.** The Mention node serializes as a shortcode `[@ id="…" label="…"]`, not a Markdown link, and labels containing `"` are truncated (#8432). (ref-tiptap-markdown-source.md, ref-tiptap-markdown-issues.md)
- **Community package deprecated.** `tiptap-markdown` (aguingand) 0.9.0: "please prefer using the official extension over this package. I don't plan to address current issues / PR." (ref-tiptap-markdown-community.md)
- **Decorations.** "Decorations change how content looks inside the editor. They do not change the document itself. They are not included when you save the editor as JSON or HTML." (ref-tiptap-decorations.md)
  - ProseMirror's `Decoration.inline(from, to, attrs, spec)` supports `inclusiveStart` and `inclusiveEnd`. `DecorationSet.map(mapping, doc, {onRemove})` remaps decorations after edits.
  - `Mapping` and `mapResult` report `deleted` and `deletedAcross`. (ref-prosemirror-decorations-mapping.md)
- **Comments.** TipTap Comments is the Pro package `@tiptap-pro/extension-comments`, from a private registry. "Comments work on the Start plan." It needs a document server through `TiptapCollabProvider`, in the cloud or on premises. (ref-tiptap-comments.md)

### Risks
- **Unchanged prose re-serialized with different bytes**, causing noisy versions, spurious "modified" states and watcher echoes. This violates the spec's "Stable format". Likelihood: high. Impact: high.
- **Silent word loss in Spanish prose.** *Inference*, not reproduced: a paragraph starting "No. …", "Ya. …", "Sí. …" or "Y) …" matches the list pattern. Likelihood: high. Impact: high.
- **Other silent loss:** `<tags>`, indented fences, double Shift+Enter, escaped markers. Likelihood: medium. Impact: high.
- **Front matter mangled** if a whole root file is handed to the editor. Likelihood: high (if it is not split off first). Impact: high.
- **Beta status, about 30 open Markdown issues, and fixes that land on `main` but not on `release/v3`.** Likelihood: high. Impact: medium.
- **Two editor instances corrupting each other** through the shared `marked` singleton (#8316). Likelihood: medium. Impact: high.
- **Long manuscripts freezing the editor** because of quadratic lexing. Likelihood: medium. Impact: medium.
- **Official comments are paid and need a server,** which does not fit an offline open-source app. Likelihood: high. Impact: low, provided the plan does not depend on them.

### Proposed gates/tests (proposals)
- **Never write editor output for unchanged content.** The engine keeps the original bytes and splices only changed blocks, keyed by source ranges. Alternatively, it skips the save when the TipTap JSON equals the JSON parsed at load. Gate: opening and saving with no edit leaves the file byte-identical, across a corpus of real Spanish prose.
- **Round-trip corpus gate.** The corpus includes:
  - paragraphs starting "No.", "Ya.", "Sí." and "Y)";
  - em-dash dialogue;
  - `R&D`, `<etiqueta-x>` and `snake_case`;
  - `[^src]` footnotes;
  - hard-wrapped lines and double hard breaks;
  - `\#`, four-backtick fences, and consecutive tables.

  Three assertions: (a) parsing, serializing and parsing again gives identical JSON; (b) serialization is idempotent; (c) the plain text is identical to the source. Any loss fails the build.
- **Front matter split.** The Rust engine strips the front matter before the editor sees the body and re-attaches it byte for byte. Gate: front matter bytes are unchanged after any prose edit.
- **Pinned versions.** Pin the exact `@tiptap/*` and `marked` versions and upgrade only through the corpus gate. Consider overriding ordered-list parsing to accept numeric markers only, and a minimal escaper.
- **Decorations only.** Spelling, mention and proposal underlines are inline decorations, never marks. Gate: the document JSON and the Markdown are identical with decorations on and off.
- **Mentions of roots** are stored as plain `[label](path.md)` links, or detected only as decorations, never as shortcode nodes. Gate: every stored mention shows up as an OKF edge.
- **Comments anchored outside the file,** in `.vivarium/` or a sidecar, by quoted text plus context. They are remapped with `Mapping` during a session and re-found by fuzzy match after external edits. Gate: a comment survives an external edit that keeps its quote, and is flagged orphaned when the quote is gone.
- **Performance.** Parsing a 150k-word fixture stays under an agreed limit, and pasting 4,000 unclosed `*` does not freeze the UI.
- **Isolation.** Each `MarkdownManager` gets its own `marked` instance. Gate: two editors with different extensions do not change each other's output.

### Unverified
- TipTap was not run. All behaviour comes from `release/v3` source and issue reports.
- The Spanish failure cases are inferred from the regex.
- Whether fix #8377 is in 3.35.2 is undetermined.

---

## 3. Claude Code headless (`claude -p`) and terms for third-party apps

**Status:** `@anthropic-ai/claude-code` latest 2.1.337 (2026-12-04), stable 2.1.332, several releases a week. Proprietary: "© Anthropic PBC. All rights reserved. Use is subject to Anthropic's Commercial Terms of Service." (ref-claude-code-version.md)

*Not legal advice.*

### Sourced facts: terms (verbatim)
- **Not allowed:** "Anthropic does not permit third-party developers to offer Claude.ai login into their own applications, or to route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their users. Moreover, developers may not collect, store, or intermediate Claude.ai credentials or session tokens — sign-in to a Claude account must complete through Anthropic's own flow." (ref-claude-legal-compliance.md)
- **Allowed:** "Nor does it prevent an end user from signing in to the unmodified Claude Code binary with their own Claude subscription, including where a platform hosts Claude Code as described under *Can customers offer Claude Code in their products?*" (ref-claude-legal-compliance.md)
- **Products that run it:** "Unless we've mutually agreed otherwise, preinstalling or running Claude Code in your products or services (e.g. in hosted sandboxes or other agent infrastructure) requires agreeing to our Commercial Terms of Service and complying with the conditions below". The conditions include "The Claude Code binary must not be modified" and "Customers may not pay for, resell, or intermediate Claude usage on their end users' behalf. Each end user must authenticate with their own … Claude subscription plan credentials". (ref-claude-legal-compliance.md)
- **Usage:** "Advertised usage limits for Pro, Max, and Ultra plans assume ordinary, individual usage of Claude Code and the Agent SDK." Anthropic "may [enforce] without prior notice". (ref-claude-legal-compliance.md)
- **Agent SDK:** "Unless previously approved, Anthropic does not allow third party developers to offer claude.ai login or rate limits for their products, including agents built on the Claude Agent SDK." The headless page presents `claude -p` as the Agent SDK used through the CLI. (ref-claude-agent-sdk-overview.md, ref-claude-headless.md)
- **Consumer Terms** prohibit, "Except when you are accessing our Services via an Anthropic API Key or where we otherwise explicitly permit it, to access the Services through automated or non-human means, whether through a bot, script, or otherwise." (ref-claude-consumer-terms.md)
- **Branding:** "You can accurately say, in plain text, that your product has Claude Code preinstalled or that it runs Claude Code. But you can't use the Claude Code or Anthropic names or logos as part of your own product, feature, or company name…" (ref-claude-legal-compliance.md)

### Sourced facts: technical
- **Bare mode.** `--bare` "doesn't use your subscription login" and "never reads OAuth credentials or the system keychain". (ref-claude-headless.md, ref-claude-authentication.md)
- **Project config runs in `-p`.** A non-bare `-p` run "runs the hooks in a project's `.claude/settings.json` and connects the MCP servers in its `.mcp.json`, even in a folder you've never trusted". The documented mitigations are `--setting-sources user`, `--settings '{"disableAllHooks": true}'` and `--strict-mcp-config`. (ref-claude-headless.md, ref-claude-permissions.md, ref-claude-cli-reference.md)
- **Output.**
  - `--output-format stream-json` requires `--verbose`.
  - The `system/init` event reports `mcp_servers` and `mcp_server_errors`.
  - An invalid `--mcp-config` entry is skipped and "The run continues and exits cleanly".
  - `--json-schema` returns `structured_output`.
  - SIGTERM gives exit code 143 and leaves the turn unfinished.
  - (ref-claude-headless.md)
- **Permissions.** (ref-claude-permission-modes.md, ref-claude-permissions.md, ref-claude-cli-reference.md)
  - From v2.1.302, a `-p` run with no mode set starts in Manual mode, where calls needing approval are denied.
  - "Claude still runs actions that need no approval in Manual mode, such as file reads inside your working directories and read-only Bash commands."
  - `dontAsk` denies anything that would prompt.
  - "Deny rules block in every mode, including `bypassPermissions`."
  - `--tools` limits only the built-in tools. MCP tools need `--disallowedTools` or `--allowedTools` rules.
- **MCP.** (ref-claude-mcp.md, ref-claude-headless.md)
  - `type` is `stdio` or `http` (alias `streamable-http`). SSE is deprecated.
  - An entry with a `url` but no `type` is read as stdio and fails.
  - HTTP entries accept `headers`, with `${VAR}` expansion. Some credential variable names expand to empty in remote headers ("such as … `NPM_TOKEN`").
  - A `-p` run waits up to `MCP_TIMEOUT` (30 s) for servers to start.
  - A tool can require approval with `_meta["anthropic/requiresUserInteraction"]: true`.

### Risks
- **Terms ambiguity: an app driving the user's subscription through `claude -p`.** The v1 design matches the "allowed" sentence: the unmodified binary, the user's own login, and no credential handling by Vivarium. But Vivarium also "runs Claude Code in [its] product". The terms do not say whether the Commercial-Terms clause covers a free local app as well as hosted ones, and the Agent SDK note forbids offering "rate limits". The spec's "offers to install it" when Claude Code is missing should also be checked against "preinstalling". Likelihood: medium. Impact: high.
- **Vivarium touching credentials** (Keychain, `~/.claude/.credentials.json`, `CLAUDE_CODE_OAUTH_TOKEN`). Likelihood: low. Impact: high.
- **Hooks or `.mcp.json` in the works folder executing,** since `--bare` is not an option with subscription login. Likelihood: medium. Impact: high.
- **"Read-only" is weaker than it sounds.** Reads and read-only Bash always run, and a user's own hooks or allow rules can approve more. Likelihood: medium. Impact: medium.
- **Silent loss of Vivarium's MCP server.** A bad config entry is skipped and the run still exits cleanly. Likelihood: medium. Impact: medium.
- **Flag and default churn,** for example "`--bare` will become the default for `-p` in a future release". Likelihood: high. Impact: medium.

### Proposed gates/tests (proposals)
- **Credential gate,** both static and at runtime. Vivarium never reads Claude credential files or Keychain items, never sets `CLAUDE_CODE_OAUTH_TOKEN` or `ANTHROPIC_*`, and never ships or patches the binary. It finds the user's own install on PATH.
- **Spawn-contract snapshot.** The argv must match exactly. An illustrative contract:

  ```
  claude -p --output-format stream-json --verbose
    --strict-mcp-config --mcp-config <per-run.json>
    --setting-sources user --settings '{"disableAllHooks":true}'
    --tools "Read,Grep,Glob" --disallowedTools "Edit,Write,NotebookEdit,Bash,WebFetch,WebSearch"
    --allowedTools "mcp__vivarium__*" --permission-mode dontAsk --no-session-persistence
  ```

  The snapshot fails if any write-capable tool or mode appears.
- **Write-integrity gate,** shared with §4. The tree hash before and after each run must be equal outside the engine's apply path.
- **MCP-loaded gate.** Abort the run if `mcp_server_errors` is non-empty or `vivarium` is not connected in `system/init`.
- **Hostile-fixture test.** A works folder with a `.claude/settings.json` hook and a `.mcp.json` server. Neither executes.
- **Version gate.** Require at least 2.1.302 and run a weekly smoke test against `latest`.
- **Manual terms gate before public release.** Get written confirmation from Anthropic for this exact pattern: a free, local, open-source app spawning the user's own CLI under the user's own login. Keep an API-key path as the fallback. UI copy says "runs Claude Code" in plain text only.

### Unverified
- The Commercial Terms, Usage Policy and Trademark Guidelines were not read.
- Whether `--setting-sources user` still loads user-level hooks and mods. The headless page implies it does.
- Whether `${VAR}` expansion applies to `--mcp-config` files.

---

## 4. OpenAI Codex with "Sign in with ChatGPT" (SIWC) for open-source local apps

**Status:** Codex CLI 0.174.0 (2026-12-04), Apache-2.0, active. The locally installed CLI is 0.172.0. (ref-codex-version.md, ref-codex-cli-reference.md)

*Not legal advice.*

### Sourced facts
- **Availability (verbatim).** "Sign in with ChatGPT is currently available to selected commercial partners through a limited trial. ChatGPT plan usage is available to all open-source partners and selected private clients." "Eligible ChatGPT Plus and Pro users can use their ChatGPT plan for AI requests in your product." (ref-openai-siwc-quickstart.md)
- **Scope (verbatim).** "These docs explain ChatGPT plan usage for open-source and locally hosted apps. If you're interested in offering it in a paid or remotely hosted app, complete the interest form." (ref-openai-siwc-token-sharing-oss.md)
- **Registration is self-serve.**
  - "The OAuth flow for OSS clients registers a **user-defined agent** during Sign in with ChatGPT."
  - "This direct flow needs neither a client secret nor a partner API key."
  - It uses `client_id=dynamic_agent_client`, `agent_name_hint` set to the app's real name, and a persisted `ext_agent_host_id`.
  - The redirect goes to a loopback on `127.0.0.1` ("Do not substitute with `localhost`") and uses PKCE S256.
  - Scopes are `offline_access resource.invoke chatgpt.tokens.use.direct`. "A valid ID token alone does not authorize ChatGPT plan usage."
  - (ref-openai-siwc-token-sharing-oss.md, ref-openai-siwc-sign-in.md)
- **Answer to the spec's open question.** The docs describe no approval step for open-source local apps. "Open-source partners" is not defined further. (ref-openai-siwc-quickstart.md, ref-openai-siwc-sign-in.md)
- **Codex's own login (verbatim).** "If you've built a local or open-source application using Codex app-server authentication, you can continue using it, though we recommend migrating to Sign in with ChatGPT … App-server authentication has never been permitted for commercial or hosted services." (ref-codex-app-server.md)
- **Tokens.** (ref-openai-siwc-sessions-tokens.md)
  - The access token lasts 1 h. The refresh token lasts 30 days and rotates.
  - "serialize refreshes … so two processes do not race a rotating token".
  - Store tokens at 0600 with atomic writes, never log them, and revoke them on sign-out.
  - "For ChatGPT Plus users, the five-hour usage limit is shared across all apps … no app receives a separate allowance."
- **Required UI.** (ref-openai-siwc-ui-ux-errors.md)
  - A "Continue with ChatGPT" button.
  - A first-use "You're using your ChatGPT plan" modal.
  - A "Using ChatGPT plan" label with a "Manage usage" link.
  - Errors with no silent fallback: 403 `subscription_sharing_user_not_eligible` and 429 `subscription_sharing_usage_limit_exceeded`.
- **Preview limits.** (ref-openai-siwc-preview-limitations.md)
  - `store:false` and `stream:true` are required.
  - Hosted MCP and connectors, file search, Code Interpreter and `tool_search` are unsupported.
  - "Codex can run shell and MCP tools … These are separate from hosted Responses tools." So a local MCP server is fine.
- **App-server under SIWC.** (ref-openai-siwc-codex-app-server.md, ref-codex-cli-reference.md, ref-codex-app-server.md)
  - Run as `codex app-server --listen stdio://` with a `-c` model-provider override (`env_key="ACCESS_TOKEN"`, `requires_openai_auth=false`).
  - "Your app must refresh the OAuth token … restart app-server with the renewed `ACCESS_TOKEN`, then resume the saved thread."
  - Only `turn.status == completed` counts as success.
  - App-server is "primarily for development and debugging and may change without notice" and is labelled `[experimental]`.
- **`codex exec`.** (ref-codex-non-interactive.md, ref-codex-cli-reference.md)
  - The sandbox is read-only by default, and `--full-auto` "is no longer supported".
  - `--json` gives JSONL events, and `--output-schema` is available.
  - A git repo is required unless `--skip-git-repo-check` is passed.
  - "Project-defined MCP servers can run commands outside the sandbox", and they load only for trusted projects.
  - A `required = true` MCP server that fails makes exec exit with an error.
- **Sandbox and approvals.** The documented read-only CI setup is `--sandbox read-only --ask-for-approval never`, using Seatbelt on macOS. `approval_policy="untrusted"` is retired. MCP tools annotated as destructive always require approval. (ref-codex-approvals-security.md)
- **MCP client config.** (ref-codex-mcp.md)
  - `[mcp_servers.<name>]` takes either stdio settings (`command`, `args`, `env`, `cwd`) or Streamable HTTP settings (`url`, `bearer_token_env_var`, `http_headers`).
  - Other keys: `required`, `enabled_tools`, `disabled_tools`, `default_tools_approval_mode`, `startup_timeout_sec` (default 10) and `tool_timeout_sec` (default 60).
  - `CODEX_HOME` "must already exist".
- **Codex's own credentials** live in plaintext `~/.codex/auth.json` or in the OS keyring. (ref-codex-auth.md)

### Risks
- **The auth route can change under v1.** SIWC plan usage is a preview, and Codex-managed login is tolerated but "we recommend migrating". Likelihood: medium. Impact: high.
- **Eligibility.** Only Plus and Pro are named, so Free, Business and Enterprise users get a 403. Plus users share a 5-hour quota with all their apps. Likelihood: high. Impact: medium. Check the author's own plan before relying on Codex for the "consistency" task.
- **Token custody moves to Vivarium on the SIWC route.** That brings refresh races, leakage through logs, and an app-server restart every hour. This is asymmetric with the Claude route, where Vivarium never holds credentials. Likelihood: medium. Impact: high.
- **Experimental app-server API churn,** with weekly 0.x releases and keys recently removed. Likelihood: high. Impact: medium.
- **MCP tools run outside the Seatbelt sandbox,** so the sandbox does not make Vivarium's tools read-only. Likelihood: low. Impact: high.
- **A paid or hosted tier** would leave the documented open-source route. Likelihood: low. Impact: high.
- **Nested `sandbox-exec` inside a signed Tauri app,** and whether MCP tools that need approval run under `approval_policy="never"`. Both undocumented. Likelihood: medium. Impact: medium.

### Proposed gates/tests (proposals)
- **Spawn-contract snapshot** for exec or app-server. Fail on `--trust`, `--dangerously-*`, `workspace-write` or `danger-full-access`. Require `required=true` for the `vivarium` MCP server.
- **Write-integrity gate,** shared with §3.
- **MCP annotations.** Every Vivarium tool declares `readOnlyHint` except `submit_proposal`. A spike confirms how tools behave under `approval_policy="never"`.
- **SIWC conformance,** if that route is kept:
  - the redirect goes to `127.0.0.1`;
  - PKCE, state and nonce are fresh on every attempt;
  - the `chatgpt.tokens.use.direct` scope is checked;
  - tokens are kept in the Keychain or at 0600;
  - a redaction test proves tokens never reach logs or crash reports;
  - refresh is single-flight;
  - sign-out revokes the tokens;
  - after a refresh, app-server restarts and the thread resumes.
- **UI checklist gate** for the required labels, plus 403 and 429 handlers with no automatic fallback.
- **Version gate** that pins a minimum Codex version and passes `--strict-config` so retired keys fail fast. Run a weekly smoke test against `latest`.
- **Manual policy gate.** While either route is used, Vivarium stays free and local. Record which route was chosen, with the date of the docs relied on.

### Unverified
- The docs page renders its flag tables client-side, so the exec flags come from the local 0.172.0 `--help`.
- Whether `codex exec` takes `-a` directly.
- Whether Business, Enterprise and Free plans are eligible.
- OpenAI's general Terms of Use were not read.

---

## 5. MCP in Rust (rmcp)

**Status:** rmcp 3.12.1 (2026-12-02), Apache-2.0, "An official Rust Model Context Protocol SDK" in the `modelcontextprotocol` org, with releases about weekly. (ref-rmcp-crates-io.md, ref-rmcp-readme.md)

### Sourced facts
- **Fast major versions.** 1.0.0 (2026-03-03), 2.0.0 (2026-06-27) and 3.0.0 (2026-07-28), each with breaking entries, and a 4.x is signalled (chrono leaving the default features). (ref-rmcp-changelog.md, ref-rmcp-crate-readme.md)
- **Spec support.** rmcp implements MCP `2026-07-28` (the current revision) and stays compatible with `2025-11-25` and earlier through negotiation. (ref-rmcp-readme.md, ref-mcp-spec-versioning.md)
- **Transports.** (ref-rmcp-readme.md, ref-rmcp-cargo-features.md)
  - `transport-io`: stdio server.
  - `transport-child-process`: stdio client.
  - `transport-streamable-http-server`: "a Tower service you can mount on any router".
  - A Unix-socket client.
  - Legacy HTTP+SSE is a "deliberate non-goal".
- **`StreamableHttpServerConfig::default()`.** (ref-rmcp-streamable-http-server-config.md)
  - `allowed_hosts` is `["localhost","127.0.0.1","::1"]`, against DNS rebinding.
  - `allowed_origins` is empty, which "disables Origin validation for backward compatibility". Requests with no `Origin` still pass. `enforce_origin_validation()` rejects any `Origin` that is present.
- **Spec security text (verbatim).** "Servers **MUST** validate the `Origin` header on all incoming connections". "When running locally, servers **SHOULD** bind only to localhost (127.0.0.1)". "Servers **SHOULD** implement proper authentication". (ref-mcp-spec-streamable-http.md)
- **stdio rules.** "the client launches the MCP server as a subprocess". The server "**MUST NOT** write anything to its `stdout` that is not a valid MCP message" and "**SHOULD** exit promptly when their standard input is closed". (ref-mcp-spec-stdio.md)
- **Custom socket transports** "**SHOULD** reuse the stdio framing". (ref-mcp-spec-transports.md)
- **Protocol changes.** The 2026-07-28 revision removed the GET stream and protocol-level sessions. rmcp serves it statelessly and keeps sessions for legacy clients. (ref-mcp-spec-streamable-http.md, ref-rmcp-readme.md)
- **Auth.** rmcp's built-in auth is OAuth 2.0. A simple bearer check is not documented; *inference*: add it as tower/axum middleware. (ref-rmcp-crate-readme.md)
- **Deprecations.** Sampling, Roots and Logging are deprecated (SEP-2577). (ref-rmcp-readme.md)
- **Both CLIs accept Streamable HTTP with a bearer header.** (ref-claude-mcp.md, ref-codex-mcp.md)

### Risks
- **API churn across majors.** Likelihood: high. Impact: medium.
- **No Origin validation by default**, so a local web page or process can reach the context tools. Likelihood: medium. Impact: high.
- **No auth on the loopback port.** Likelihood: medium. Impact: high.
- **stdio needs a bridge binary**, because each CLI spawns its own server: app-not-running errors and socket discovery follow. HTTP instead brings port discovery and a per-run config. Likelihood: high. Impact: medium.
- **The CLIs and rmcp settling on different protocol eras,** stateless versus session-based. Likelihood: medium. Impact: medium.
- **Building on deprecated sampling or roots.** Likelihood: low. Impact: medium.

### Proposed gates/tests (proposals)
- **Pin `rmcp = "=3.12.x"`.** Every upgrade re-runs the MCP contract suite.
- **Contract test.** `tools/list` equals an allowlist (read tools plus `submit_proposal`). Calling every tool against a fixture leaves the works tree hash unchanged; only `.vivarium/` may change.
- **HTTP security tests.**
  - A request with no token gets 401.
  - `Origin: https://evil.example` gets 403.
  - `Host: evil.example` is rejected.
  - The server listens only on 127.0.0.1 or ::1.
  - The token is random for each launch and is written only to a 0600 per-run config.
- **If a stdio bridge is used:** stdout carries only JSON-RPC, and the process exits within N ms of stdin closing.
- **Interop smoke test.** The pinned real `claude` and `codex` connect and call one read tool.

### Unverified
- GitHub API rate limits blocked stars, issues and pushed_at.
- The rmcp OAuth doc and the 3.x migration guide were not read.

---

## 6. SQLite from Rust, and the file watcher on macOS

**Status:**

| Crate | Version | Released | License |
|---|---|---|---|
| rusqlite | 0.43.0 | 2026-11-15 | MIT |
| libsqlite3-sys | 0.40.0 (bundles SQLite 3.54.1) | not recorded | MIT |
| sqlx | 0.9.1 | 2026-11-18 | MIT OR Apache-2.0 |
| notify | 9.0.0 | 2026-11-21 | CC0-1.0 |
| notify-debouncer-full | 0.8.0 | 2026-11-21 | MIT OR Apache-2.0 |

(ref-rusqlite-crates-io.md, ref-rusqlite-libsqlite3-sys-bundled-version.md, ref-sqlx-crates-io.md, ref-notify-crates-io.md, ref-notify-debouncer-full-crates-io.md)

### Sourced facts
- **rusqlite `bundled`.** The README calls it "the right choice for most programs that control their own SQLite databases". It is not a default feature; without it, rusqlite needs system SQLite 3.45.3 or newer. (ref-rusqlite-readme.md)
- **Bundled build flags.** Bundled builds pass `-DSQLITE_ENABLE_FTS5`, and also FTS3, JSON1, RTREE, STAT4, `DEFAULT_FOREIGN_KEYS=1` and `THREADSAFE=1`. No extra feature is needed for FTS5. (ref-rusqlite-libsqlite3-sys-build.md)
- **FTS5 and Spanish.** The unicode61 tokenizer removes diacritics by default, so `año` matches `ano`. The porter stemmer "is designed for use with English language terms only". (ref-rusqlite-sqlite-fts5.md)
- **sqlx.** It is async and bundles SQLite through its `sqlite` feature. Its compile-time macros need `DATABASE_URL` or offline data. "Only one version of `libsqlite3-sys` may appear in the dependency tree", and sqlx-sqlite accepts libsqlite3-sys `>=0.30.1, <0.41.0`. (ref-sqlx-readme.md, ref-sqlx-sqlite-lib.md, ref-sqlx-sqlite-cargo.md)
- **notify 9.0.0 is new.** It was released 17 days ago after nine release candidates, and two macOS fixes are still unreleased (late events right after the first `watch`, #1120). (ref-notify-changelog.md)
- **Backend.** macOS uses FSEvents by default. The `macos_kqueue` feature switches `RecommendedWatcher` to kqueue, which needs one file descriptor per watched entry. (ref-notify-docs.md)
- **FSEvents behaviour in notify.** (ref-notify-fsevent-backend.md, ref-notify-config.md)
  - "Renames use `RenameMode::Any`, since FSEvents does not pair the old and new paths."
  - `MustScanSubDirs` arrives as `Flag::Rescan`.
  - Latency defaults to zero with `NoDefer`.
- **Apple's guidance.** Events "may be coalesced into a single event". On `MustScanSubDirs` "you must do a full scan". Treat the events list "as advisory rather than a definitive list". (ref-notify-apple-fsevents-guide.md)
- **notify's documented known problems.** (ref-notify-docs.md)
  - Editors save by truncating, or by creating a new file and replacing the old one.
  - On FSEvents, a renamed watched root keeps its watch at the old path.
  - On APFS, `fs::copy` raises metadata events on the source file.
  - The number of stream roots is limited by the file-descriptor limit.
  - NFS may emit no events.
- **notify-debouncer-full.** It matches rename From/To pairs, "Optionally keeps track of the file system IDs" on macOS, and drops duplicate Create events. notify's known problems "also apply to debounced events". (ref-notify-debouncer-full-docs.md)
- **Open macOS issues.** (ref-notify-issues-macos.md, ref-notify-issue-272.md, ref-notify-issue-240.md)
  - #272: duplicate Create events.
  - #240: events only when the file is closed.
  - #181: renames confuse the debouncer.
  - #626: a moved subdirectory has no from/to paths.
  - #541: changes missed after `git checkout .`.
  - #412: large watches drop events.
  - #150: debounced events lost.
- **Tauri's fs plugin.** Its `watch` feature is built on `notify = "9"` and `notify-debouncer-full = "0.8"`. (ref-notify-tauri-fs-plugin-cargo.md)

### Risks
- **An external change missed or coalesced, then overwritten by an app save.** Likelihood: medium. Impact: high.
- **Atomic saves and git checkouts** arriving as Create/Rename(Any)/Remove bursts that cannot be paired. Likelihood: high. Impact: medium.
- **The app's own saves echoing back** as "changed outside". Likelihood: high. Impact: medium.
- **Event storms** from `.vivarium/` (SQLite WAL) and `.git/` inside the watched tree. Likelihood: high. Impact: low.
- **notify 9.0.0 is fresh** and has unreleased macOS fixes. Likelihood: medium. Impact: medium.
- **Feature unification silently switching to kqueue.** Likelihood: low. Impact: medium.
- **Spanish search quality,** from diacritic folding and an English-only stemmer. Likelihood: high. Impact: low to medium.
- **A libsqlite3-sys conflict** if rusqlite and sqlx both enter the tree, for example through tauri-plugin-sql. Likelihood: medium. Impact: medium.
- **Works folders on iCloud Drive or network mounts.** *Not verified.* Likelihood: medium. Impact: high.

### Proposed gates/tests (proposals)
- **Optimistic write gate.** Before every save, compare the on-disk hash with the hash last read. If they differ, it is a conflict and the file is never overwritten. Test it by changing the file between the read and the save.
- **Watcher fixture suite on macOS CI.** Cover an atomic save (temp file then rename), truncate and write, `git checkout` of 50 files, rename and delete. After the debounce window and a rescan, the index must equal a fresh full scan.
- **Rescan handling.** Treat `Rescan` and `RenameMode::Any` as "dirty subtree, rescan". A unit test injects a Rescan event.
- **Echo suppression.** A save made by the app raises no external-change notice.
- **Ignored paths.** Writes under `.vivarium/` and `.git/` cause no index work.
- **Backend assertion.** Assert `RecommendedWatcher::kind() == WatcherKind::Fsevent`.
- **Rebuild gate.** Deleting `.vivarium/` and rebuilding gives identical query results and an identical graph export for the fixture corpus.
- **Build gate.**
  - `cargo tree -d` shows exactly one libsqlite3-sys.
  - `sqlite_version()` equals the pinned version.
  - Creating an `fts5` table succeeds.
- **Spanish search decision.** Choose `remove_diacritics` explicitly, with a test of `año` against `ano`.

*Researcher's view, not sourced:* rusqlite with `bundled` fits a single-process, regenerable index better than sqlx, which brings async machinery and compile-time macros without a matching need.

### Unverified
- The iCloud and FileProvider behaviour of FSEvents.
- sqlx's SQLite threading.
- The Tauri fs watch documentation page (only its Cargo.toml was read).
- Some issue pages and Apple's guide were read through a summarizing fetch. The quotes in those ref files are as the fetch returned them.

---

## 7. Local dictation with NVIDIA Parakeet (multilingual)

**Status:** `nvidia/parakeet-tdt-0.6b-v3` is still NVIDIA's newest multilingual Parakeet (released 2025-08-14, card updated 2026-08-05). The weights are CC BY 4.0. (ref-parakeet-tdt-v3.md)

### Sourced facts
- **Model.** (ref-parakeet-tdt-v3.md)
  - 600M parameters and 25 European languages, including Spanish.
  - "The model automatically detects the language of the audio and transcribes it without requiring additional prompting." The card documents no way to force a language.
  - It adds punctuation and capitalization and gives word and segment timestamps.
  - Input is 16 kHz mono.
  - Up to 24 min of audio with full attention, or 3 h with local attention.
  - Streaming exists only through a NeMo chunked-inference Python script.
- **Platform support.** NVIDIA supports the model only with NeMo on NVIDIA GPUs and Linux. (ref-parakeet-tdt-v3.md)
- **Spanish WER (card's figures).** 3.45 on FLEURS es_419, 4.39 on MLS and 3.41 on CoVoST2, with punctuation and capitalization excluded. (ref-parakeet-tdt-v3.md)
- **License.** CC BY 4.0, "ready for commercial/non-commercial use". Anyone who shares the weights must give attribution and a license link and say whether they modified the weights; an int8 or Core ML conversion counts as a modification. A hyperlink is enough. (ref-parakeet-tdt-v3.md, ref-parakeet-ccby40.md)
- **Download sizes.** All conversions are tagged CC BY 4.0. (ref-parakeet-tdt-v3.md, ref-sherpa-onnx.md, ref-fluidaudio.md, ref-mlx-parakeet.md)

  | Form | Size |
  |---|---|
  | `.nemo` (FP32) | 2.51 GB |
  | sherpa-onnx int8 | about 671 MB |
  | Core ML (FluidAudio) | about 445 MB, or about 298 MB in int4, plus about 36 MB |
  | MLX | 2.5 GB |

- **Runtimes callable from Rust or Tauri.**

  | Runtime | Version | License | Notes |
  |---|---|---|---|
  | **sherpa-onnx** | 2.0.3 (2026-11-22) | Apache-2.0 | Official `sherpa-onnx` and `sherpa-onnx-sys` Rust crates. `build.rs` downloads prebuilt libraries unless `SHERPA_ONNX_LIB_DIR` or `SHERPA_ONNX_ARCHIVE_DIR` is set. `provider="coreml"` is accepted, and an unknown provider falls back to CPU. The v3 docs show offline decoding plus VAD "simulated streaming", and the Rust Parakeet example uses the English model. (ref-sherpa-onnx.md) |
  | **FluidAudio** | 0.18.6 (2026-12-08) | Apache-2.0 | Swift 6 and Core ML, runs on the Neural Engine, macOS 14+, about 110× real-time on an M4 Pro by its own claim. Downloads models from Hugging Face, or from a mirror. Rust access through `fluidaudio-rs` 0.14.8 (MIT), which has a small user base. (ref-fluidaudio.md) |
  | **parakeet-rs** | 0.4.4 | MIT OR Apache-2.0 | Pins `ort =2.0.0-rc.15`. Its README: "CTC and TDT take up to about 4 to 5 minutes of audio". (ref-parakeet-rs.md) |
  | **transcribe-rs** | 0.3.12 | MIT | "0.3.0 is a large migration… expect potential issues". (ref-parakeet-rs.md) |
  | **parakeet-mlx** | 0.8.0 | Apache-2.0 | Python only, so Tauri would need a Python sidecar. (ref-mlx-parakeet.md) |
  | **sherpa-rs** | archived | n/a | Community crate. (ref-sherpa-onnx.md) |

- **Newer NVIDIA models.** `nemotron-3.5-asr-streaming-0.6b` streams in 40 languages including Spanish, but uses the **OpenMDW-1.1** license, not CC BY. (ref-parakeet-rs.md)

### Risks
- **No true streaming.** Text appears per pause or VAD chunk. Likelihood: high. Impact: medium.
- **Language cannot be forced,** so short phrases or phrases full of invented names may come out in another language. *Inference.* Likelihood: medium. Impact: medium.
- **sherpa-onnx's network download at build time** hurts reproducibility and the supply chain. Likelihood: high. Impact: medium.
- **A 0.3–0.7 GB model** needs either bundling or a download with integrity checks and resume. Likelihood: high. Impact: medium.
- **Converted-model accuracy for Spanish is unpublished.** Likelihood: medium. Impact: medium.
- **CoreML silently falling back to CPU.** Likelihood: medium. Impact: low.
- **FluidAudio and its Rust wrapper** are pre-1.0 and change often. Likelihood: medium. Impact: medium.
- **Missing CC BY attribution.** Likelihood: low. Impact: low to medium.
- **A future swap to an OpenMDW model** brings a license mix-up. Likelihood: low. Impact: medium.

### Proposed gates/tests (proposals)
- **Spanish accuracy gate** on es-ES clips with reference transcripts, including the author's own voice and invented names. WER must stay at or below an agreed threshold, and the output must be detected as Spanish. The spec already says quality "has to be measured with the author's own voice".
- **Offline gate.** Once the model is installed, dictation passes with networking disabled. The audio is never written to disk.
- **Integrity gate.** The model is pinned by SHA-256, and an interrupted download resumes or fails cleanly.
- **Reproducible build** with vendored native libraries and no network.
- **Execution-provider assertion,** so CoreML is actually active when configured.
- **Latency gate:** a 10 s clip on a baseline M1 within N ms.
- **Long-input test:** 10 minutes of audio split by VAD, with no lost or duplicated words.
- **Attribution test:** the credits show the model URL, the CC BY 4.0 URL and a note of the conversion.

### Unverified
- RAM use and latency on Apple Silicon (the only figure is FluidAudio's own claim).
- Spanish WER of the int8 and Core ML conversions.
- Microphone permission (Info.plist and entitlements) for Tauri on macOS.

---

## 8. "Listen" (macOS system voices) and local Spanish spellcheck

### Sourced facts: Listen
- **AVSpeechSynthesizer.** (ref-avspeech-synthesizer.md)
  - macOS 10.14+, not deprecated.
  - Utterances queue up, and speech can be paused, continued or stopped at a boundary. "you need to manually retain it until speech concludes".
  - `write(_:toBufferCallback:)` (macOS 10.15+) produces audio buffers, and a variant also returns marker metadata.
  - `speechVoices()` lists installed voices, and `availableVoicesDidChangeNotification` fires when that list changes.
  - Quality levels are default, enhanced and premium. Enhanced and premium "you must download to use".
  - A delegate (`AVSpeechSynthesizerDelegate`) reports progress.
- **NSSpeechSynthesizer** is deprecated in macOS 14: "Use AVSpeechSynthesizer in AVFoundation instead". (ref-avspeech-synthesizer.md)
- **Spanish availability.** Apple lists Spanish (Spain) and Spanish (Mexico) for "Read & Speak" on macOS. (ref-avspeech-macos-feature-availability.md)
- **Forum reports (anecdotal).** No speech output on macOS 15.1.1–15.3, and "no API for the app to know if there are enhanced or premium voices available to download". (ref-avspeech-forums.md)
- **tauri-plugin-tts** 0.2.1 (MIT, single maintainer) uses AVSpeechSynthesizer on macOS. On desktop it has no pause or resume, no error event and no word or range event. It depends on the `tts` crate 0.26, last released 2024-07-06. (ref-avspeech-tauri-plugin-tts.md)
- **objc2 bindings.** `objc2-avf-audio` 0.3.2 (Zlib OR Apache-2.0 OR MIT) covers AVSpeechSynthesizer, including the write-to-buffer and marker callbacks, behind the `AVSpeechSynthesis` feature. The framework crates have had no release since 2025-10-04, though the repo is active. (ref-objc2-bindings.md)
- **Web Speech API.** Safari has supported `speechSynthesis`, including the boundary event, since Safari 7. There is no separate compatibility entry for WKWebView. (ref-avspeech-webspeech-bcd.md)

### Sourced facts: spellcheck
- **NSSpellChecker.** (ref-spell-nsspellchecker.md)
  - `availableLanguages` lists the installed spellcheck languages.
  - `checkSpelling(of:startingAt:language:…)` returns the range of the first misspelling. `requestChecking(…)` checks in the background.
  - `ignoreWord` applies per document tag.
  - `learnWord` "Adds the word to the spell checker dictionary". Its scope is not documented.
  - It is covered by `objc2-app-kit` 0.3.2 (ref-objc2-bindings.md).
- **WKWebView built-in spellcheck.** The HTML `spellcheck` attribute is only an on/off switch. The language and UI are left to the engine, and the page has no API to read the flagged words or to add words. (ref-spell-html-spellcheck.md)
- **spellbook** 0.4.2 (MPL-2.0) is pure Rust and reads Hunspell dictionaries. It calls itself "alpha", says complex compounding "may work less well", and has no phonetic suggestions. zspell and hunspell-rs are stale. (ref-spell-spellbook.md)
- **Hunspell and Nuspell.** Hunspell 1.7.6 is MPL 1.1 / GPL 2.0 / LGPL 2.1. Nuspell 5.1.9 is LGPL-3.0-or-later and needs ICU. (ref-spell-hunspell.md)
- **Spanish dictionaries.** RLA-ES v2.9 (2025-01-02) is the set LibreOffice ships, and it covers es_ES, es_MX, es_US and a general `es`. Its license is a choice of "GNU GPL versión 3 o posterior, GNU LGPL versión 3 o posterior o MPL versión 1.1 o posterior". es_ES is about 885 KB. (ref-spell-rla-es.md)

### Risks
- **WKWebView's own spellcheck flags root names** and cannot be read or taught, which conflicts with the spec's rule that spelling uses root names and aliases. Likelihood: high. Impact: medium.
- **tauri-plugin-tts cannot drive the Listen player** (no pause, no range events), so a custom objc2 bridge is needed. Likelihood: high. Impact: medium.
- **Default voices are mediocre.** Better voices need a manual download that the app can neither list nor trigger. Likelihood: high. Impact: low to medium.
- **Silent-speech regressions** on some macOS versions. Likelihood: medium. Impact: medium.
- **Offset mismatches** between UTF-16 NSRange, UTF-8 Rust and ProseMirror positions, in accented text. Likelihood: medium. Impact: medium.
- **`learnWord` may write to the user's system-wide dictionary.** Likelihood: medium. Impact: low to medium.
- **spellbook is alpha,** which matters for Spanish affix rules. Likelihood: medium. Impact: medium.
- **objc2 versions must match those used by tao and wry,** and AppKit calls must happen on the main thread. Likelihood: medium. Impact: low.
- **Bundling RLA-ES** requires shipping the text of the license chosen. Likelihood: low. Impact: low.

### Proposed gates/tests (proposals)
- **Listen smoke test** with no speakers. Synthesize a Spanish sentence with `write(_:toBufferCallback:)` and require a non-silent PCM buffer within a timeout.
- **Voice inventory.** An `es-*` voice exists, or the UI shows a "download a Spanish voice" guide.
- **Sentence highlighting** comes from the engine's own sentence split: one utterance per sentence, with progress from the delegate. *The delegate method names were not verified; spike first.* Gate: the highlighted sentence matches the audio for a fixture.
- **Pause, resume and stop** each reach the expected state within N ms.
- **Offset round-trip property test** over accents, ñ, emoji and combining marks, shared with §2 and §7.
- **Spellcheck fixture.** "pingüino", "acción" and "jamás" are accepted. "accion" and "pinguino" are flagged and get suggestions. Root names and aliases are never flagged. WKWebView's own spellcheck is off (`spellcheck="false"`), so there is only one source of underlines.
- **Deterministic backend.** If spellbook with a bundled RLA-ES es_ES is chosen, pin the dictionary by SHA-256 with a manifest and the LICENSE, and get the same results on every machine. NSSpellChecker results depend on the OS, so they are not stable in CI.
- **No system side effects.** Project words live in the project (a custom dictionary file or `.vivarium/`). If NSSpellChecker is used, the system user dictionary is unchanged.

### Unverified
- Apple's support page HT206175 returned HTTP 429.
- Where `learnWord` stores words.
- Whether WKWebView's spellcheck uses NSSpellChecker internally.
- How `speechSynthesis` behaves inside a Tauri WKWebView.
- The AVSpeechSynthesizerDelegate per-range callback names.
- The forum threads seen only in search results; no claim relies on them.
- Context7 was not used for items 7 and 8. Facts come from the official repositories, registries and docs listed.

---

## Source files

Each `ref-*.md` in `gdd/sources/` has a `source:` URL and `date: 2026-12-08`.

| Item | Ref files |
|---|---|
| 1 | `ref-okf-spec-0.3.md`, `ref-okf-repo.md` |
| 2 | `ref-tiptap-*.md` (10 files), `ref-prosemirror-decorations-mapping.md` |
| 3 | `ref-claude-*.md` (10 files) |
| 4 | `ref-openai-siwc-*.md` (7 files), `ref-codex-*.md` (7 files) |
| 5 | `ref-rmcp-*.md` (6 files), `ref-mcp-spec-*.md` (4 files) |
| 6 | `ref-rusqlite-*.md` (6 files), `ref-sqlx-*.md` (4 files), `ref-notify-*.md` (13 files) |
| 7 | `ref-parakeet-*.md` (3 files), `ref-sherpa-onnx.md`, `ref-fluidaudio.md`, `ref-mlx-parakeet.md` |
| 8 | `ref-avspeech-*.md` (5 files), `ref-objc2-bindings.md`, `ref-spell-*.md` (5 files) |

Some excerpts went through a summarizing fetch tool rather than a raw download. Those files say so in their opening lines, and their quoted passages are as the tool returned them.
