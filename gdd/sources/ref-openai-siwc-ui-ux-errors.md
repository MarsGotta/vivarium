---
source: https://developers.openai.com/siwc/ui-ux-guidelines
date: 2026-12-08
---
# SIWC — UI/UX guidelines and Errors and recovery (excerpts)

Retrieved via `https://developers.openai.com/siwc/ui-ux-guidelines.md` and `https://developers.openai.com/siwc/token-sharing-open-source/errors-and-recovery.md`. Verbatim.

## UI/UX (required/recommended UI)

> Show a welcome modal only the first time a user signs in to your app with ChatGPT plan usage enabled. … Use a clear confirmation, such as **You're using your ChatGPT plan**, with a **Got it** action.

> When requests use the user's ChatGPT plan, display **Using ChatGPT plan** near the composer or model selector. Include a **Manage usage** link to ChatGPT usage settings

> When your app receives a usage-limit error, direct the user to ChatGPT usage settings. The limit may apply to their ChatGPT plan or specifically to your app.

> **Your app must clearly show which of its plans support ChatGPT plan usage.**

## Errors and recovery

> If the result contains a valid ID token without that permission, retain the sign-in but mark ChatGPT plan usage as disabled. A coding harness still needs a way to pay for inference, so offer a clear choice: enable ChatGPT plan usage or configure another supported billing path, such as the user's own API …

> ChatGPT plan usage errors stop inference. OpenAI does not silently switch the request to another billing path.

| Code | HTTP | Guidance (verbatim, trimmed) |
| - | - | - |
| `subscription_sharing_user_not_eligible` | 403 | ChatGPT plan usage is unavailable for the selected user, workspace, or policy. Explain the restriction; do not repeat the same request or loop through OAuth. |
| `subscription_sharing_usage_limit_exceeded` | 429 | Pause new requests that use the user's ChatGPT plan and link to ChatGPT settings → Usage. … an app-specific limit can also apply. |

> Direct-admission status `503`: Direct routing is unavailable or not enabled.
