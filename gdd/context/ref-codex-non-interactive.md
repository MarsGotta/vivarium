---
source: https://learn.chatgpt.com/docs/non-interactive-mode
date: 2026-12-08
---
# Codex — Non-interactive mode (`codex exec`) (excerpts)

Note: `developers.openai.com/codex/llms.txt` now points Codex docs to `learn.chatgpt.com/docs/…`. Retrieved via the `.md` twin. Verbatim.

> While `codex exec` runs, Codex streams progress to `stderr` and prints only the final agent message to `stdout`.

> Use `--ephemeral` when you don't want to persist session rollout files to disk

## Permissions and safety

> By default, `codex exec` runs in a read-only sandbox. In automation, set the least permissions needed for the workflow:
> - Allow edits: `codex exec --sandbox workspace-write "<task>"`
> - Allow broader access: `codex exec --sandbox danger-full-access "<task>"`

> `--full-auto` is no longer supported. Update scripts to use `--sandbox workspace-write`, or use `--approve-for-me` to route approval requests through automatic review with the workspace-write sandbox.

> Local `codex exec` and `codex review` runs load project configuration and project-defined MCP servers only for trusted projects, even in a writable sandbox. Pass `--trust` to save trust for this and future chats. Project-defined MCP servers can run commands outside the sandbox.

> Use `--ignore-user-config` when you need a run that doesn't load `$CODEX_HOME/config.toml`, and `--ignore-rules` when you need to skip user and project execpolicy `.rules` files for a controlled automation environment.

> If you configure an enabled MCP server with `required = true` and it fails to initialize, `codex exec` exits with an error instead of continuing without that server.

## Machine-readable output

> When you enable `--json`, `stdout` becomes a JSON Lines (JSONL) stream so you can capture every event Codex emits while it's running. Event types include `thread.started`, `turn.started`, `turn.completed`, `turn.failed`, `item.*`, and `error`.
>
> Item types include agent messages, reasoning, command executions, file changes, MCP tool calls, web searches, and plan updates.

> use `--output-schema` to request a final response that conforms to a JSON Schema.

## Authentication in automation

> `codex exec` reuses saved CLI authentication by default.

> API keys are the right default for automation because they are simpler to provision and rotate. Use this path only if you specifically need to run as your Codex account.
>
> Treat `~/.codex/auth.json` like a password: it contains access tokens.
>
> Do not use this workflow for public or open-source repositories. (context: "Use ChatGPT-managed auth in CI/CD (advanced)")

## Git repository required

> Codex requires commands to run inside a Git repository to prevent destructive changes. Override this check with `codex exec --skip-git-repo-check` if you're sure the environment is safe.
