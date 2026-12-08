---
source: https://github.com/modelcontextprotocol/rust-sdk/blob/main/crates/rmcp/Cargo.toml
date: 2026-12-08
---

Verbatim excerpt of the [features] table of crates/rmcp/Cargo.toml (main branch), plus the Unix-only dependency comment.

```toml
[features]
default = ["base64", "chrono", "macros", "server"]
local = ["rmcp-macros?/local"]
client = ["dep:tokio-stream"]
server = ["transport-async-rw", "schemars", "dep:pastey", "uuid"]
macros = ["dep:rmcp-macros", "dep:pastey"]
elicitation = ["dep:url"]

# SEP-2322 requestState integrity helper (HMAC-SHA256 seal/open codec)
request-state = ["dep:hmac", "dep:zeroize", "base64"]
skills-fs = ["server", "base64", "dep:cap-std", "dep:cap-fs-ext", "dep:yaml_serde", "dep:windows-sys"]

# reqwest http client
__reqwest = ["dep:reqwest"]

reqwest = ["__reqwest", "reqwest?/rustls"]

reqwest-tls-no-provider = ["__reqwest", "reqwest?/rustls-no-provider"]

reqwest-native-tls = ["__reqwest", "reqwest?/native-tls"]

server-side-http = [
  "uuid",
  "dep:rand",
  "dep:tokio-stream",
  "dep:http",
  "dep:http-body",
  "dep:http-body-util",
  "dep:bytes",
  "dep:sse-stream",
  "tower",
  "base64",
]

transport-worker = ["dep:tokio-stream"]

# SSE stream parsing utilities (used by streamable HTTP client for SSE-formatted responses)
client-side-sse = ["dep:sse-stream", "dep:http", "dep:bytes", "base64"]

# Streamable HTTP client
transport-streamable-http-client = ["client-side-sse", "transport-worker"]
transport-streamable-http-client-reqwest = ["transport-streamable-http-client", "__reqwest"]
transport-streamable-http-client-unix-socket = [
  "transport-streamable-http-client",
  "dep:hyper",
  "dep:hyper-util",
  "dep:http-body-util",
  "dep:http",
  "dep:bytes",
  "tokio/net",
]

transport-async-rw = ["tokio/io-util", "tokio-util/codec"]
transport-io = ["transport-async-rw", "tokio/io-std", "tokio/net"]
transport-child-process = [
  "transport-async-rw",
  "tokio/process",
  "dep:process-wrap",
]
which-command = [
  "transport-child-process",
  "dep:which",
]
transport-streamable-http-server = [
  "transport-streamable-http-server-session",
  "server-side-http",
  "transport-worker",
]
transport-streamable-http-server-session = [
  "transport-async-rw",
  "transport-worker",
  "uuid",
  "dep:async-trait",
  "dep:tokio-stream",
  "dep:bytes",
  "dep:http",
  "dep:http-body",
  "dep:http-body-util",
  "dep:sse-stream",
]
# transport-ws = ["transport-io", "dep:tokio-tungstenite"]
tower = ["dep:tower-service"]
auth = ["dep:async-trait", "dep:oauth2", "__reqwest", "dep:url"]
auth-client-credentials-jwt = ["auth", "dep:jsonwebtoken", "uuid"]
auth-enterprise-managed = ["auth", "base64"]
schemars = ["dep:schemars"]
# `chrono::DateTime` arguments for the `Annotations` builders, plus schemars chrono support
chrono = ["dep:chrono", "schemars?/chrono04"]

```

Unix-only dependency note (verbatim):
```toml
# the stdio pipe transport reopens `/proc/self/fd` with `O_NONBLOCK`;
# the child process transport sends `SIGTERM` during graceful shutdown
[target.'cfg(unix)'.dependencies]
libc = "0.2"
```
