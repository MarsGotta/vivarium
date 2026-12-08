---
source: https://code.claude.com/docs/en/permission-modes
date: 2026-12-08
---
# Claude Code — Choose a permission mode (excerpts)

Retrieved via `https://code.claude.com/docs/en/permission-modes.md`. Verbatim.

## Available modes

| Mode | What runs without asking | Best for |
| :- | :- | :- |
| `default` | File reads inside your working directories and other actions that need no approval, such as starting a subagent | Sensitive work, unfamiliar code |
| `acceptEdits` | Reads, file edits, and common filesystem commands (`mkdir`, `touch`, `mv`, `cp`, etc.) | Iterating on code you're reviewing |
| `plan` | Reads, plus classifier-approved commands when auto mode is available | Exploring a codebase before changing it |
| `auto` | Everything, with background safety checks | Long tasks, reducing prompt fatigue |
| `dontAsk` | File reads inside your working directories and pre-approved tools; anything that would prompt is denied, though a mod you installed can still approve some of those calls | Locked-down CI and scripts |
| `bypassPermissions` | Everything | Isolated containers and VMs only |

> Modes set the baseline. Layer permission rules on top to pre-approve or block specific tools. Deny rules block in every mode, including `bypassPermissions`. … Allow rules have no effect in `bypassPermissions`.

> * Writes outside the working directories while `permissions.blockWritesOutsideWorkingDirectories` is on: Claude Code refuses `Write`, `Edit`, and `NotebookEdit` calls there … The key doesn't limit shell commands, MCP tools, or the programs hooks run, so use sandboxing to limit where shell commands write. Requires Claude Code v2.1.314 or later.

## Common setups (row)

> | Run in CI with an exact allowlist | `claude -p "run the test suite" --permission-mode dontAsk --allowedTools "Bash(npm test)" "Read"` | None beyond what your CI runner provides | … |

## Which mode a `-p` run starts in

> | `claude -p` or the Agent SDK | `default` |

> In Claude Code v2.1.302 or later, `claude -p` and Agent SDK runs with no permission mode set start in Manual mode. … Calls needing approval are denied unless you approve them with an allow rule, hook, `canUseTool` callback, or `--permission-prompt-tool`.

> Before v2.1.302, these runs could start in auto mode if they didn't fetch feature flags, for example on a third-party provider or with `DISABLE_TELEMETRY`.

> If you set `"auto"` or `"bypassPermissions"` in `.claude/settings.json` or `.claude/settings.local.json`, the value doesn't take effect.

## dontAsk mode

> If you set `dontAsk` mode, Claude Code auto-denies every tool call that would otherwise prompt you, though a mod you installed can still approve some of those calls. … Don't rely on `dontAsk` to stop a tool call a mod makes itself.

> Claude still runs actions that need no approval in Manual mode, such as file reads inside your working directories and read-only Bash commands. Most calls that your `permissions.allow` rules or a PreToolUse hook approve run too.

> * **MCP tools marked `_meta["anthropic/requiresUserInteraction"]`**: these are denied because their approval card needs an answer this mode can't collect.

## bypassPermissions

> `bypassPermissions` mode disables permission prompts and safety checks so tool calls execute immediately, including writes to protected paths.
