---
source: https://code.claude.com/docs/en/headless
date: 2026-12-08
---
# Claude Code — Run Claude Code programmatically (headless, `claude -p`) (excerpts)

Retrieved via `https://code.claude.com/docs/en/headless.md`. Verbatim excerpts.

## Basic usage / exit codes

> Add the `-p` (or `--print`) flag to any `claude` command to run it non-interactively.

> Claude Code exits with code 0 on success and a non-zero code when the run fails, so your scripts can branch on the exit status. If you pass an invalid flag, Claude Code reports the error to stderr before the run starts. When a failure happens inside the run, such as missing authentication, Claude Code prints the failure as the result on stdout.

## Bare mode (and its auth limitation)

> Add `--bare` to reduce startup time by skipping auto-discovery of your hooks, skills, custom commands, subagents, MCP servers, auto memory, and CLAUDE.md. Without it, `claude -p` discovers and loads them as an interactive session would, including anything configured in the working directory or `~/.claude`.

> [!WARNING] If you omit `--bare`, `claude -p` runs the hooks in a project's `.claude/settings.json` and connects the MCP servers in its `.mcp.json`, even in a folder you've never trusted. You see no workspace trust dialog and no per-server approval prompt.

> Set `ANTHROPIC_API_KEY` before running it, because bare mode doesn't use your subscription login

> In bare mode, Claude Code never reads OAuth credentials or the system keychain. For the Anthropic API, set `ANTHROPIC_API_KEY` in the environment, with a key created in the Claude Console, or supply an `apiKeyHelper` in the `--settings` JSON.

> * **MCP servers**: only servers supplied on the command line connect, for example with `--mcp-config`.

> [!NOTE] `--bare` is the recommended mode for scripted and SDK calls that don't need hooks, and will become the default for `-p` in a future release.

## Stopping a run

> If you stop a `claude -p` run with SIGTERM, for example with `kill` or from a process supervisor, Claude Code exits with code 143. Claude Code leaves the turn that was in progress unfinished and records no result for it. To end the turn instead, send SIGINT, or call the Agent SDK's `interrupt()`, before you stop the process.

## Structured output

> Use `--output-format` to control how responses are returned:
> * `text` (default): plain text output
> * `json`: structured JSON with result, session ID, and metadata
> * `stream-json`: newline-delimited JSON for real-time streaming

> To get output conforming to a specific schema, use `--output-format json` with `--json-schema` and a JSON Schema definition. The response includes metadata about the request (session ID, usage, etc.) with the structured output in the `structured_output` field.

> If a run ends without valid structured output, for example because Claude declined the request, the response has no `structured_output` field. Before your script uses `structured_output`, check that the field is present.

> Use `--output-format stream-json` with `--verbose` and `--include-partial-messages` to receive tokens as they're generated. Each line is a JSON object representing an event

> Find each `result` message by `type`, because a message such as a task notification can follow a result and start another turn.

> [!NOTE] Piped stdin is capped at 10MB.

## Session metadata and MCP load failures

> The `system/init` event reports session metadata including the model, tools, MCP servers, and loaded plugins. It is the first event in the stream unless startup events precede it

> The event also carries an optional `capabilities` array of strings naming the protocol behaviors this Claude Code version implements ... Check it to feature-detect instead of comparing version strings

> When you pass `--mcp-config` with `-p`, Claude Code waits for still-pending servers before running the first turn, up to the `MCP_TIMEOUT` startup timeout, 30 seconds by default.

> Claude Code validates each `--mcp-config` entry at startup and skips entries that fail validation, for example a `url` entry with no `type`. The run continues and exits cleanly, so check these fields to catch a server that never loaded:
> | `mcp_servers` | array | MCP servers in the session, each with `name` and `status` |
> | `mcp_server_errors` | array | `--mcp-config` entries skipped by config validation ... The key is omitted when there are no errors, so a CI gate can fail on a non-empty array |

> When you redirect stderr, or when a program such as a CI runner or an SDK host captures it, Claude Code prints no warning. It reports the skipped entries only in the `mcp_server_errors` field.

## Auto-approve tools / permission modes in -p

> Calls to tools you didn't list run if they need no approval. In a Manual mode `claude -p` run, a call that needs approval is denied unless something approves it, such as a `PermissionRequest` hook or a `--permission-prompt-tool`. With Claude Code v2.1.302 or later, `claude -p` runs start in Manual mode when nothing sets a permission mode.

> * **`dontAsk`**: Claude Code denies every call that would otherwise prompt, which is useful for locked-down CI runs, though a mod you installed can still approve some of those calls.
>   Actions that need no approval in Manual mode still run, such as file reads in your working directories and the read-only command set. Actions covered by your `--allowedTools` entries or `permissions.allow` rules also run.

## Unattended runs

> Pass `--permission-prompts none` when nobody is available to answer permission prompts ... Anything that would prompt is denied unless a `PermissionRequest` hook allows it, Claude is told that nobody can approve the request and not to retry it, and the run continues.

> With `--output-format stream-json`, denials appear as `permission_denied` system messages, and the final result message lists them in `permission_denials`.

> [!NOTE] The `--permission-prompts` flag requires Claude Code v2.1.259 or later.

## Commands in -p

> * Built-in commands that only run in the terminal interface, such as `/login`, aren't available.

## MCP work when a run ends

> A `claude -p` run doesn't wait for MCP work in the background ... MCP calls that automatic backgrounding moved: the call's result is lost.
