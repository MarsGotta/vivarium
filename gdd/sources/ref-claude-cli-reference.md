---
source: https://code.claude.com/docs/en/cli-reference
date: 2026-12-08
---
# Claude Code — CLI reference (selected flag rows, verbatim)

Retrieved via `https://code.claude.com/docs/en/cli-reference.md`.

| Flag | Description (verbatim, trimmed only where marked …) |
| - | - |
| `--print`, `-p` | Print response without interactive mode (see Agent SDK documentation for programmatic usage details). |
| `--output-format` | Specify output format for print mode (options: `text`, `json`, `stream-json`) |
| `--input-format` | Specify input format for print mode (options: `text`, `stream-json`) |
| `--include-partial-messages` | Include partial streaming events in output. Requires `--print` and `--output-format stream-json` |
| `--verbose` | Enable verbose logging, shows full turn-by-turn output. |
| `--json-schema` | Get validated JSON output matching a JSON Schema after the agent completes its workflow (print mode only). … |
| `--mcp-config` | Load MCP servers from JSON files or strings (space-separated). When you pass this flag with `-p`, Claude Code waits for still-pending servers to connect before running the first turn, up to the `MCP_TIMEOUT` startup timeout, 30 seconds by default … The wait requires Claude Code v2.1.221 or later |
| `--strict-mcp-config` | Skip the MCP servers configured in places such as `.mcp.json`, `~/.claude.json`, or a plugin, and load the ones you pass with `--mcp-config`. |
| `--allowedTools`, `--allowed-tools` | Tools that execute without prompting for permission, apart from reads from network paths. See permission rule syntax for pattern matching. To restrict which tools are available, use `--tools` instead. |
| `--disallowedTools`, `--disallowed-tools` | Deny rules. A bare tool name removes the matching tools from Claude's context: `"Edit"` removes Edit, `"*"` removes every tool, and `"mcp__*"` removes every MCP tool. A scoped rule such as `Bash(rm *)` leaves the tool available and denies only calls that match as written. … |
| `--tools` | Restrict which built-in tools Claude can use. Use `""` to disable all, `"default"` for the default set, or tool names like `"Bash,Edit,Read"`. On macOS, Linux, and WSL, the default set leaves out `Glob` and `Grep` … The flag doesn't affect MCP tools; to deny those too, use `--disallowedTools "mcp__*"`. … |
| `--permission-mode` | Begin in a specified permission mode. Accepts `default`, `acceptEdits`, `plan`, `auto`, `dontAsk`, `bypassPermissions`, or `manual` as an alias for `default`. … Overrides `defaultMode` from settings files. |
| `--permission-prompt-tool` | Specify an MCP tool to handle permission prompts in non-interactive mode. Pass the full name, such as `mcp__<server>__<tool>` … |
| `--permission-prompts` | Set who answers permission prompts in print mode. With the default `host`, Claude Code sends them to the Agent SDK host or the `--permission-prompt-tool` tool. Pass `none` when nobody can answer, and Claude Code denies them instead. … Requires Claude Code v2.1.259 or later |
| `--dangerously-skip-permissions` | Skip permission prompts. Equivalent to `--permission-mode bypassPermissions`. |
| `--max-turns` | Limit the number of agentic turns (print mode only). No limit by default. … |
| `--max-budget-usd` | Stop the run once estimated spend on API calls reaches this amount (print mode only). … client-side cost estimate … |
| `--append-system-prompt` | Append custom text to the end of the default system prompt |
| `--system-prompt` | Replace the entire system prompt with custom text |
| `--no-session-persistence` | Disable session persistence so sessions are not saved to disk and cannot be resumed. Print mode only. |
| `--setting-sources` | Comma-separated list of setting sources to load (`user`, `project`, `local`). |
| `--settings` | Path to a settings JSON file or an inline JSON string. Values you set here override the same keys in your `settings.json` files for this session, but most lists merge with theirs. … |
| `--bare` | Minimal mode: skip auto-discovery of your hooks and of skills, custom commands, subagents, MCP servers, auto memory, and CLAUDE.md so scripted calls start faster. … Claude has access to Bash, file read, and file edit tools. Sets `CLAUDE_CODE_SIMPLE`. |
| `--add-dir` | Add additional working directories for Claude to read and edit files. Grants file access; … |
| `--disable-slash-commands` | Disable all skills and commands for this session |
| `--model` | Sets the model for the current session with a model alias such as `sonnet`, `opus`, `haiku`, or `fable`, or a model's full name. |
