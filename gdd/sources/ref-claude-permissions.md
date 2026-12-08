---
source: https://code.claude.com/docs/en/permissions
date: 2026-12-08
---
# Claude Code — Configure permissions (excerpts)

Retrieved via `https://code.claude.com/docs/en/permissions.md`. Verbatim.

## Read-only commands (run without prompt in every mode)

> Claude Code recognizes a built-in set of Bash commands as read-only and runs them without a permission prompt in every mode, except as `permissions.blockReadsOutsideWorkingDirectories` changes for paths outside your working directories. The set includes `ls`, `cat`, `echo`, `pwd`, `head`, `tail`, `grep`, `find`, `wc`, `which`, `diff`, `stat`, `du`, `cd`, and read-only forms of `git`. The set is not configurable; to require a prompt for one of these commands, add an `ask` or `deny` rule for it.

> A redirect such as `ls > out.txt` adds a check on the target.

> Bash permission patterns that try to constrain command arguments are fragile.

> Note that using WebFetch alone doesn't prevent network access. If Bash is allowed, Claude can still use `curl`, `wget`, or other tools to reach any URL.

## MCP rule syntax

> To match every tool from an MCP server, write `mcp__<server>__*`. To match one tool, write its full name, `mcp__<server>__<tool>`.

> **Names with characters such as `.` or spaces**: those characters become `_`

## Project allow rules and workspace trust

> Claude Code shows the trust dialog in interactive terminal sessions, but not in `claude -p` or SDK sessions.

## What runs before you trust a folder (table, `claude -p` column)

| What the repository supplies | `claude -p` or the SDK, folder never trusted |
| :- | :- |
| Hooks in settings files, the `env` block and helper commands such as `apiKeyHelper`, and a project skill's hooks and `allowed-tools` | Used |
| `permissions.allow` rules and `additionalDirectories` in `.claude/settings.json` | Not used. Claude Code prints a `this workspace has not been trusted` warning to stderr |
| Servers in `.mcp.json`, including ones the repository approves in its own settings | Connected without asking, approved or not. … |

> Before you run `claude -p` in a repository you didn't write, decide what it may run on your machine:
>
> * Pass `--setting-sources user`, or set the SDK's `settingSources` without project settings, so Claude Code reads neither the project's settings files nor its `.mcp.json`
> * Start with `--bare` so Claude Code skips hooks, skills, custom commands, subagents, and `.mcp.json` servers from the project. The project's `env` block and helpers such as `awsAuthRefresh` in its settings files still apply, and Claude Code reads `apiKeyHelper` only from `--settings`
> * Pass `--settings '{"disableAllHooks": true}'` to turn hooks off for that run. Setting it in your user settings alone isn't enough, because the repository's project settings take precedence over yours and can set it back to `false`
> * Add a `disabledMcpjsonServers` entry to reject a `.mcp.json` server by name in every session type
