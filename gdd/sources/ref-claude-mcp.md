---
source: https://code.claude.com/docs/en/mcp
date: 2026-12-08
---
# Claude Code — Connect Claude Code to tools via MCP (excerpts)

Retrieved via `https://code.claude.com/docs/en/mcp.md`. Verbatim.

## Transports

> HTTP servers are the recommended option for connecting to remote MCP servers.

> When configuring MCP servers via JSON in `.mcp.json`, `~/.claude.json`, or `claude mcp add-json`, the `type` field accepts `streamable-http` as an alias for `http`.

> A JSON entry that has a `url` but no `type` is a configuration error, because Claude Code reads an entry with no `type` as a stdio server.

> [!WARNING] The SSE (Server-Sent Events) transport is deprecated. Use HTTP servers instead, where available.

> Stdio servers run as local processes on your machine. They're ideal for tools that need direct system access or custom scripts.

> Claude Code sets `CLAUDE_PROJECT_DIR` in the spawned server's environment to the project root

## How Claude Code stops a stdio server

> * **On macOS and Linux**: Claude Code sends `SIGINT`, then `SIGTERM` if the process is still running 100 milliseconds later, then `SIGKILL` after a further 400 milliseconds.

## Time limits

> * **Per server**: add a `timeout` field in milliseconds to that server's configuration entry
> * **Across servers**: set `MCP_TOOL_TIMEOUT`

> The idle window defaults to five minutes for HTTP, SSE, WebSocket, and claude.ai connector servers, and to 30 minutes for stdio servers.

> a main-conversation call that runs past two minutes moves to a background task first.

## Marking a tool as requiring approval

> If you're building an MCP server, you can mark a tool as requiring explicit approval by setting `_meta["anthropic/requiresUserInteraction"]` to `true` in the tool's `tools/list` response entry. The value must be the JSON Boolean `true`; any other value is ignored.

## HTTP headers and environment-variable expansion (added in a second pass, same page, 2026-12-08)

> # Example with authentication header
> ... `--header "Authorization: Bearer your-token"`

> You can reference an environment variable in a server's `command`, `args`, `env`, `url`, or `headers` value, in either of two forms:
> * `${VAR}`: expands to the value of environment variable `VAR`
> * `${VAR:-default}`: expands to the value of `VAR` if `VAR` is set, or to `default` if it is unset

Example from the page (verbatim):

```json
{
  "mcpServers": {
    "api-server": {
      "type": "http",
      "url": "${API_BASE_URL:-https://api.example.com}/mcp",
      "headers": {
        "Authorization": "Bearer ${API_KEY}"
      }
    }
  }
}
```

### Credential variables that read as empty (verbatim)

> In a remote server's `url` and `headers`, Claude Code reads credential variables from your environment as empty rather than expanding them. This keeps a project's `.mcp.json` or a plugin from sending your Claude Code or cloud provider credentials to a server it names. If you write `Bearer ${ANTHROPIC_AUTH_TOKEN}`, the server receives `Bearer ` with no credential and rejects the request, usually with a `401`. Claude Code reports that as a failed connection.

> The covered names are:
> * Claude Code's own credentials, such as `ANTHROPIC_API_KEY` and `ANTHROPIC_AUTH_TOKEN`
> * Your cloud provider's credentials, such as `AWS_BEARER_TOKEN_BEDROCK`
> * Other credentials your environment carries, such as `HTTPS_PROXY` and `NPM_TOKEN`

> A covered name reads as empty whether or not you have set the variable, and a `:-default` fallback on it is ignored.

> A name outside this set, such as `API_KEY`, expands as written.

Note (reader's, not the page's): the list is given with "such as", so the exact rule for which names count as credentials is not stated. The section heading names `.mcp.json`; the page does not say explicitly that the same expansion applies to a file passed with `--mcp-config`.
