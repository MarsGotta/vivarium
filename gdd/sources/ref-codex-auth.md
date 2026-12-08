---
source: https://learn.chatgpt.com/docs/auth
date: 2026-12-08
---
# Codex — Authentication (excerpts)

Retrieved via the `.md` twin. Verbatim.

> Codex supports two ways for a person to sign in when using OpenAI models:
> - Sign in with ChatGPT for subscription access
> - Sign in with an API key for usage-based access

> When you sign in with ChatGPT from the ChatGPT desktop app, Codex CLI, or IDE extension, the sign-in flow opens a browser window. After you sign in, the browser returns your credentials to Codex.

> (Codex CLI) Run `codex login`, then complete the browser flow. This is the default authentication path when no valid session is available.

> When you sign in with an API key, Codex uses standard API pricing instead of included ChatGPT plan credits.

> Use API key authentication for programmatic Codex CLI workflows, such as CI/CD jobs. Don't expose Codex execution in untrusted or public environments.

> Run `codex login status` to see the active authentication method.

## Login caching / storage

> Codex caches login details locally in a plaintext file at `~/.codex/auth.json` or in your OS-specific credential store.

> For sign in with ChatGPT sessions, Codex refreshes tokens automatically during use before they expire

> `cli_auth_credentials_store` … `file` stores credentials in `auth.json` under `CODEX_HOME` (defaults to `~/.codex`). `keyring` stores credentials in your operating system credential store and fails if it is unavailable. `auto` uses the OS credential store when available, otherwise falls back to `auth.json`. `ephemeral` keeps credentials in memory only for the current process.

> If you use file-based storage, treat `~/.codex/auth.json` like a password
