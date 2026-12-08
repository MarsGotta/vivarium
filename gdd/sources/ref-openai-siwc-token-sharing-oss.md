---
source: https://developers.openai.com/siwc/token-sharing-open-source
date: 2026-12-08
---
# Sign in with ChatGPT — ChatGPT plan usage for open-source apps: Overview (excerpts)

Retrieved via the Markdown twin `https://developers.openai.com/siwc/token-sharing-open-source.md`. Verbatim.

> ChatGPT plan usage is an optional capability within Sign in with ChatGPT. In addition to identity scopes, your open-source app can request permission to use the user's ChatGPT plan for eligible Responses API requests. This does not grant access to their ChatGPT conversations or other account context.

> _These docs explain ChatGPT plan usage for open-source and locally hosted apps. If you're interested in offering it in a paid or remotely hosted app, complete the [interest form](https://openai.com/form/sign-in-with-chatgpt-interest/)._

> The OAuth flow for OSS clients registers a **user-defined agent** during Sign in with ChatGPT. Before the first sign-in, choose and persist the required `ext_agent_host_id`.

## A client vs. an agent host

> A client is the OAuth registration a user authorizes for your tool during Sign in with ChatGPT. In this dynamic-registration flow, each issued `client_id` is bound to the authenticated user and the workspace selected during registration.

> An agent host is the environment where an instance of your tool runs, such as a laptop installation or a self-hosted VM. Your app defines what counts as one host and when its lifecycle begins and ends. Restarting the tool or signing in again does not by itself create a new host.

> **Host-ID:** Generate and persist a stable `ext_agent_host_id` for each host separately. Choose and persist the host ID before its first sign-in. Use an opaque value, not an email, user ID, or other user-identifying value. A host ID is not an authentication credential.

Accepted host-ID formats: `urn:ietf:params:oauth:jwk-thumbprint:…` (recommended, RFC 9278), `urn:uuid:…` (UUIDv4), `did:key:<key>`.

> A public-key-derived host ID is currently an identifier only. OpenAI does not verify possession of the private key as part of this flow.

## From first launch to first inference

> On first launch, your client prepares a host ID and opens the browser for sign-in, client registration, and consent to use the user's ChatGPT plan. It exchanges the authorization code for OAuth tokens, validates the ID token and granted scopes, and stores the user's basic account info and credentials. It then uses the access token to send a Responses API request and process the stream through completion. Later sign-ins reuse the saved client ID.

Illustration text (verbatim): "It calls the Responses API with a bearer access token, store: false, and stream: true, then processes stream events through response.completed."

Sub-pages listed: UI/UX guidelines, Sign in, Accounts and sessions, Models and inference, Codex app-server, Self-hosted VMs, Token reference, Errors and recovery, Preview limitations.
