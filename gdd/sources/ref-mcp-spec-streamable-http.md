---
source: https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http
date: 2026-12-08
---

Verbatim excerpts (Markdown rendition) of the MCP 2026-07-28 Streamable HTTP binding page.

## Intro and Security & Endpoint (verbatim)
````markdown
# Streamable HTTP

> [!NOTE]
>
> Streamable HTTP was introduced in protocol version 2025-03-26 as a replacement
> for the \[HTTP+SSE transport]\[http-sse] from protocol version 2024-11-05.

> [!NOTE]
>
> Revision 2026-07-28 changed the behavior of Streamable HTTP. Clients must
> ensure they handle backwards compatibility correctly. Changes included:
>
> * Removal of the GET stream endpoint.
> * Removal of protocol-level sessions.
>
> See the [changelog](https://modelcontextprotocol.io/specification/2026-07-28/changelog.md) and
> [Backward Compatibility](#backward-compatibility) below.

In the **Streamable HTTP** transport, the server operates as an independent
process that can handle multiple client connections. At a glance:

* The server exposes a single HTTP endpoint (the **MCP endpoint**) that
  accepts POST.
* The client sends every JSON-RPC request or notification as its own HTTP
  POST.
* The server answers each request with either a single JSON object or a
  [Server-Sent Events][sse] (SSE) stream scoped to that request, carrying
  request-related notifications followed by the final response.
* Server-to-client interactions (sampling, elicitation, roots) are embedded
  in results as input requests per
  [Multi Round-Trip Requests (MRTR)][mrtr] ([SEP-2322][sep-2322]).
* Long-lived change notifications (such as list changes and resource updates)
  are delivered on the response stream of a
  [`subscriptions/listen`][subscriptions-listen] request.

See [Message Flow](#message-flow) for sequence diagrams of these
interactions.

The server **MUST** provide a single HTTP endpoint path (hereafter referred to
as the **MCP endpoint**) that supports POST. For example, this could be a URL
like `https://example.com/mcp`.

[http-sse]: https://modelcontextprotocol.io/specification/2024-11-05/basic/transports.md#http-with-sse

[sse]: https://en.wikipedia.org/wiki/Server-sent_events

## Security & Endpoint

When implementing Streamable HTTP transport:

1. Servers **MUST** validate the `Origin` header on all incoming connections
   to prevent DNS rebinding attacks.
   * If the `Origin` header is present and invalid, servers **MUST** respond
     with HTTP 403 Forbidden. The HTTP response body **MAY** comprise a
     JSON-RPC *error response* that has no `id`.
2. When running locally, servers **SHOULD** bind only to localhost
   (127.0.0.1) rather than all network interfaces (0.0.0.0).
3. Servers **SHOULD** implement proper authentication for all connections.

Without these protections, attackers could use DNS rebinding to interact with
local MCP servers from remote websites.

## Sending Messages

Every JSON-RPC message sent from the client **MUST** be a new HTTP POST
request to the MCP endpoint.
````

## Deprecated HTTP+SSE (verbatim)
````markdown
### HTTP+SSE Transport (2024-11-05)

> [!WARNING]
>
> **Deprecated**: The \[HTTP+SSE transport]\[http-sse] from protocol version
> 2024-11-05 has been deprecated since protocol version `2025-03-26` and is
> classified as Deprecated under the [feature lifecycle
> policy](https://modelcontextprotocol.io/community/feature-lifecycle.md#deprecating-a-feature)
> ([SEP-2596](https://github.com/modelcontextprotocol/modelcontextprotocol/pull/2596)).
> New implementations **SHOULD NOT** adopt it; existing implementations
> **SHOULD** migrate to [Streamable
> HTTP](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http.md). It is
> eligible for removal in a future revision; see the [deprecated features
> registry](https://modelcontextprotocol.io/specification/2026-07-28/deprecated.md).

````
