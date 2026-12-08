---
source: https://developers.openai.com/siwc/token-sharing-open-source/sign-in
date: 2026-12-08
---
# SIWC open-source — Registration and sign-in (excerpts)

Retrieved via the `.md` twin. Verbatim.

> Start first-time registration with `client_id=dynamic_agent_client`, include the host's `ext_agent_host_id`, and set `agent_name_hint` to your app's actual name, used consistently across installations. After the user names and authorizes the agent, the callback returns its issued `client_id`. … This direct flow needs neither a client secret nor a partner API key.

> When the user first opens your tool, show a Sign in with ChatGPT button labeled **Continue with ChatGPT**, following the UI/UX Guidelines for approved OpenAI branding.

Authorization endpoint: `https://auth.openai.com/api/accounts/authorize`; token endpoint: `https://auth.openai.com/api/accounts/oauth/token`.

Key parameters (verbatim cells, trimmed):
- `redirect_uri`: "Use an HTTP loopback callback on `127.0.0.1` from initial registration onward, for example `http://127.0.0.1:1455/auth/callback`. … only the port may vary. … Do not substitute with `localhost`."
- `scope`: "Identity scopes: `openid profile email`. ChatGPT plan usage scopes: `offline_access resource.invoke chatgpt.tokens.use.direct`."
- `resource`: `https://api.openai.com/v1`
- PKCE `code_challenge_method`: `S256`; fresh `state` and `nonce` per attempt.

> Check the token response's granted scopes for `chatgpt.tokens.use.direct` before proceeding to inference. A valid ID token alone does not authorize ChatGPT plan usage.

> Store credential files under an app-defined path such as `~/.config/YOUR_TOOL/`. Write files atomically with owner-only permissions (`0600` on Unix), and never commit or log them. Replace the access token, expiry, granted scopes, and rotating refresh token together after a successful refresh.
