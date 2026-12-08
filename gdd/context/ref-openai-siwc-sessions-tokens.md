---
source: https://developers.openai.com/siwc/token-sharing-open-source/profiles-and-sessions
date: 2026-12-08
---
# SIWC open-source — Accounts and sessions; Token reference (excerpts)

Retrieved via the `.md` twins of `/siwc/token-sharing-open-source/profiles-and-sessions` and `/siwc/token-sharing-open-source/token-reference` (second URL: https://developers.openai.com/siwc/token-sharing-open-source/token-reference). Verbatim.

## Refreshing tokens

> Store and use the latest replacement, and serialize refreshes for the same session so two processes do not race a rotating token.

## Credential security

> Keep access, refresh, and retained ID tokens in protected local or self-hosted runtime storage. Keep tokens out of browser storage, source control, logs, analytics, and support transcripts.

> Never put access or refresh tokens in URLs.

> If credentials are compromised, instruct the user to disconnect the app in ChatGPT Settings.

## Sign out

> When signing out, revoke the renewable session using the `revocation_endpoint` from `https://auth.openai.com/.well-known/openid-configuration`.

## Usage limits

> For ChatGPT Plus users, the five-hour usage limit is shared across all apps where they use their ChatGPT plan, including private and open-source clients. Usage in one app contributes to the same five-hour usage total, and no app receives a separate allowance. The five-hour usage limit does not apply for Pro users.

## Token lifetimes (token-reference page)

> Access tokens are valid for one hour (`expires_in: 3600`).
>
> Refresh tokens are valid for 30 days. Each successful refresh returns a replacement refresh token with a fresh 30-day lifetime.
