---
source: https://learn.chatgpt.com/docs/extend/mcp
date: 2026-12-08
---
# Codex — Model Context Protocol (client configuration excerpts)

Retrieved via the `.md` twin. Verbatim.

> - **STDIO servers**: Servers that run as a local process (started by a command).
> - **Streamable HTTP servers**: Servers that you access at an address.

> For more fine-grained control, edit `~/.codex/config.toml` or a project-scoped `.codex/config.toml`.
> Configure each MCP server with a `[mcp_servers.<server-name>]` table in the configuration file.

## STDIO servers
> - `command` (required) … `args` … `env` … `env_vars` … `cwd`

## Streamable HTTP servers
> - `url` (required): The server address.
> - `bearer_token_env_var` (optional): Environment variable name for a bearer token to send in `Authorization`.
> - `http_headers` (optional): Map of header names to static values.
> - `env_http_headers` (optional): Map of header names to environment variable names (values pulled from the environment).

> If no credential source resolves, Codex can connect to the server without authentication.

## Other options
> - `startup_timeout_sec` (optional): Timeout (seconds) for the server to start. Default: `10`.
> - `tool_timeout_sec` (optional): Timeout (seconds) for the server to run a tool. Default: `60`.
> - Set `required = true` to make startup fail if this enabled server isn't ready.
> - `enabled_tools` (optional): Tool allow list.
> - `disabled_tools` (optional): Tool deny list (applied after `enabled_tools`).
> - `default_tools_approval_mode` (optional): Default approval behavior for tools from this server. Supported values are `auto`, `prompt`, `writes`, and `approve`. The `writes` mode prompts for tools that aren't marked read-only.
> - `tools.<tool>.approval_mode` (optional): Per-tool approval behavior override.

## Environment variables page (https://learn.chatgpt.com/docs/config-file/environment-variables, retrieved same day)

> | `CODEX_HOME` | CLI, IDE extension, app-server, installers | `~/.codex` | Sets the root for Codex state, including config, auth, logs, sessions, skills, and standalone package metadata. If you set it, the directory must already exist. |
