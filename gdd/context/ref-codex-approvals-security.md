---
source: https://learn.chatgpt.com/docs/agent-approvals-security
date: 2026-12-08
---
# Codex — Agent approvals & security (excerpts)

Retrieved via the `.md` twin. Verbatim.

## Retired policy

> Codex and ChatGPT Work no longer support `approval_policy = "untrusted"`. The retired setting can prevent either client from starting.

## Two layers

> - **Sandbox mode**: What Codex can do technically (for example, where it can write and whether it can reach the network) when it executes model-generated commands.
> - **Approval policy**: When Codex must ask you before it executes an action (for example, leaving the sandbox, using the network, or running commands outside a trusted set).

> **Codex CLI / IDE extension**: OS-level mechanisms enforce sandbox policies. Defaults include no network access and write permissions limited to the active workspace.

> Destructive app/MCP tool calls always require approval when the tool advertises a destructive annotation (unless the tool advertises a read annotation, which takes priority).

## Combinations table (rows)

| Intent | Flags / config | Effect |
| - | - | - |
| Safe read-only browsing | `--sandbox read-only --ask-for-approval on-request` | Codex can read files and run commands within the read-only sandbox. Actions outside the sandbox can require approval. |
| Read-only non-interactive (CI) | `--sandbox read-only --ask-for-approval never` | Codex can read files and run commands within the read-only sandbox; it never asks for approval. |
| Dangerous full access | `--dangerously-bypass-approvals-and-sandbox` (alias: `--yolo`) | No sandbox; no approvals _(not recommended)_ |

> For a middle ground, `approval_policy = { granular = { ... } }` lets you keep specific approval prompt categories interactive while automatically rejecting others. The granular policy covers sandbox approvals, execpolicy-rule prompts, MCP prompts, `request_permissions` prompts, and skill-script approvals.

## Protected paths in writable roots

> - `<writable_root>/.git` is protected as read-only whether it appears as a directory or file.

## OS-level sandbox

> - **macOS** uses Seatbelt policies and runs commands using `sandbox-exec` with a profile (`-p`) that corresponds to the `--sandbox` mode you selected.

## Prompt injection

> Prompt injection can cause the agent to fetch and follow untrusted instructions.
