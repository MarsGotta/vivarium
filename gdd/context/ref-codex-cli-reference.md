---
source: https://learn.chatgpt.com/docs/developer-commands?surface=cli
date: 2026-12-08
---
# Codex CLI — Developer commands reference (excerpts) + local `--help`

Retrieved via `https://learn.chatgpt.com/docs/developer-commands.md`. The flag tables on that page are client-rendered (`<ConfigTable …/>`) and were not present in the Markdown, so flag lists below come from the locally installed CLI (`codex-cli 0.172.0`, `codex exec --help`, `codex --help`, run read-only on 2026-12-08).

## From the docs page (verbatim)

> The CLI inherits most defaults from `~/.codex/config.toml`. Any `-c key=value` overrides you pass at the command line take precedence for that invocation.

> ### `codex app-server`
> Launch the Codex app server locally. This is primarily for development and debugging and may change without notice.

> `codex app-server --listen stdio://` keeps the default JSONL-over-stdio behavior, and `codex app-server --stdio` is an alias for that transport.

> ### `codex mcp-server`
> The `codex mcp-server` command and standalone `codex-mcp-server` binary have been removed. Use the Codex app server instead.

> - Use `--sandbox workspace-write` for unattended local work that can stay inside the workspace, and avoid `--dangerously-bypass-approvals-and-sandbox` unless you are inside a dedicated sandbox VM.

## From local `codex exec --help` (0.172.0), verbatim option lines

- `-c, --config <key=value>` — "Override a configuration value that would otherwise be loaded from `~/.codex/config.toml`. Use a dotted path (`foo.bar.baz`) to override nested values. The `value` portion is parsed as TOML."
- `--strict-config` — "Error out when config.toml contains fields that are not recognized by this version of Codex"
- `-s, --sandbox <SANDBOX_MODE>` — "[possible values: read-only, workspace-write, danger-full-access]"
- `--approve-for-me` — "Route approval requests through automatic review using the workspace-write sandbox"
- `--dangerously-bypass-approvals-and-sandbox` — "EXTREMELY DANGEROUS."
- `-C, --cd <DIR>`, `--add-dir <DIR>`, `--skip-git-repo-check`, `--ephemeral`
- `--trust` — "Save trust for this project and future chats, including MCP commands outside the sandbox."
- `--ignore-user-config` — "Do not load `$CODEX_HOME/config.toml`; auth still uses `CODEX_HOME`"
- `--ignore-rules`, `--output-schema <FILE>`, `--json` ("Print events to stdout as JSONL"), `-o, --output-last-message <FILE>`
- Note: `codex exec --help` does not list `--ask-for-approval`; it is a top-level `codex` option: `-a, --ask-for-approval <APPROVAL_POLICY>` with values `on-request` and `never`. (Inference, unverified: in `exec` the policy would be set with `-c approval_policy="never"`.)
- `codex --help` lists `app-server` as "[experimental] Run the app server or related tooling".
