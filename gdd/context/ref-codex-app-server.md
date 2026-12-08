---
source: https://learn.chatgpt.com/docs/app-server
date: 2026-12-08
---
# Codex — App Server (excerpts)

Retrieved via the `.md` twin. Verbatim.

> Codex app-server is the interface Codex uses to power rich clients (for example, the Codex VS Code extension). Use it when you want a deep integration inside your own product: authentication, conversation history, approvals, and streamed agent events. The app-server implementation is open source in the Codex GitHub repository (openai/codex/codex-rs/app-server).

> If you are automating jobs or running Codex in CI, use the Codex SDK instead.

## Protocol

> Like MCP, `codex app-server` supports bidirectional communication using JSON-RPC 2.0 messages (with the `"jsonrpc":"2.0"` header omitted on the wire).
> Supported transports:
> - `stdio` (`--listen stdio://`, default): newline-delimited JSON (JSONL).
> - `websocket` (`--listen ws://IP:PORT`, experimental and unsupported) …

> WebSocket transport is experimental and unsupported. … Non-loopback WebSocket listeners currently allow unauthenticated connections by default during rollout

## Auth endpoints — permission statement (verbatim, full paragraph)

> If you've built a local or open-source application using Codex app-server authentication, you can continue using it, though we recommend migrating to Sign in with ChatGPT so users have greater control over and visibility into their usage. See developer docs for Sign in with ChatGPT here, and our implementation cookbook here. App-server authentication has never been permitted for commercial or hosted services. We launched Sign in with ChatGPT to support these use cases, and we're excited to see what you build. Join our partner waitlist here.

## Authentication modes

> - **API key (`apikey`)** - the caller supplies an OpenAI API key with `type: "apiKey"`, and Codex stores it for API requests.
> - **ChatGPT managed (`chatgpt`)** - Codex owns the ChatGPT OAuth flow, persists tokens, and refreshes them automatically. …
> - **ChatGPT external tokens (`chatgptAuthTokens`)** - experimental and intended for host apps that already own the user's ChatGPT auth lifecycle. The host app supplies an `accessToken`, `chatgptAccountId`, and optional `chatgptPlanType` directly, and must refresh the token when asked.

> Use this experimental mode only when a host application owns the user's ChatGPT auth lifecycle and supplies tokens directly. Clients must set `capabilities.experimentalApi = true` during `initialize` before using this login type.

## Threads / sandbox

`thread/start` example params (verbatim): `"model": "gpt-6.1-sol", "cwd": "/Users/me/project", "approvalPolicy": "never", "sandbox": "workspace-write", "serviceName": "my_app_server_client"`.

> `sandboxPolicy` supports explicit read-access controls:
> - `readOnly`: optional `access` (`{ "type": "fullAccess" }` by default, or restricted roots).

## Approvals

> Depending on a user's Codex settings, command execution and file changes may require approval. The app-server sends a server-initiated JSON-RPC request to the client, and the client responds with a decision payload.
> - File change decisions: `accept`, `acceptForSession`, `decline`, `cancel`.
