---
source: https://github.com/notify-rs/notify/blob/main/README.md
date: 2026-12-08
---

Verbatim excerpts from the notify repository README (main branch).

````markdown


- [Notify Documentation][notify-docs]
- [Notify Types Documentation][notify-types-docs]
- [Mini Debouncer Documentation][debouncer-mini-docs]
- [Full Debouncer Documentation][debouncer-full-docs]
- [File ID][file-id-docs]
- [Examples][examples]
- [Changelog][changelog]
- [Upgrading from notify v8 to v9](./docs/UPGRADING_V8_TO_V9.md)
- [Upgrading from notify v4 to v5](./docs/UPGRADING_V4_TO_V5.md)
- Minimum supported Rust version: **1.91**

As used by: [alacritty], [cargo watch], [cobalt], [deno], [docket], [mdBook],
[rust-analyzer], [watchexec], [watchfiles], [xi-editor], [zed]
and others.

(Looking for desktop notifications instead? Have a look at [notify-rust] or
[alert-after]!)

## Minimum Supported Rust Version (MSRV) Policy

We follow these MSRV rules:

- The current MSRV is **1.91**.
- MSRV bumps do NOT require a major release and may happen in minor releases.
- The MSRV may be updated when needed, but support for the current stable Rust release and the previous two stable releases (N, N-1, N-2) is always guaranteed.
  - For example, if the current stable version is 1.85, we guarantee support for 1.85, 1.84, and 1.83, so the minimum supported Rust version will be **at most** 1.83.
- MSRV is bumped only when needed, e.g.:
  - required by dependencies

## Platforms

- Linux / Android: inotify
- FreeBSD: inotify when built natively on 14.5+; kqueue otherwise (use `freebsd_inotify` for cross-builds)
- macOS: FSEvents (default) or kqueue, see features
- Windows: ReadDirectoryChangesW
- iOS / NetBSD / OpenBSD / DragonflyBSD: kqueue
- All platforms: polling

## License

notify is licensed under the [CC Zero 1.0][cc0].    
notify-types is licensed under the [MIT] or [Apache-2.0][apache] license.  
notify-debouncer-mini is licensed under the [MIT] or [Apache-2.0][apache] license.  
notify-debouncer-full is licensed under the [MIT] or [Apache-2.0][apache] license.  
file-id is licensed under the [MIT] or [Apache-2.0][apache] license.

````
