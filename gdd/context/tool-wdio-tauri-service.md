---
source: https://github.com/webdriverio/desktop-mobile/blob/wdio-tauri-service%40v1.5.1/packages/tauri-service/README.md
date: 2026-12-08
---

# @wdio/tauri-service v1.5.1 README

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## README head

(lines 1-37 of the source file)

~~~~~
# @wdio/tauri-service

[![@wdio/tauri-service](https://img.shields.io/badge/@wdio-tauri--service-FFC131?labelColor=1a1a1a&style=plastic)](https://www.npmjs.com/package/@wdio/tauri-service)
[![Version](https://img.shields.io/npm/v/@wdio/tauri-service?color=28a745&labelColor=1a1a1a)](https://www.npmjs.com/package/@wdio/tauri-service)
[![Downloads](https://img.shields.io/npm/dw/@wdio/tauri-service?color=6f42c1&labelColor=1a1a1a)](https://www.npmjs.com/package/@wdio/tauri-service)

WebdriverIO service for testing Tauri applications on Windows, Linux, and macOS.

Enables cross-platform E2E testing of Tauri apps via the extensive WebdriverIO ecosystem.

## Features

- 🚗 Automatic tauri-driver installation and management
- 🔧 Automatic Edge WebDriver management on Windows
- 📦 Automatic Tauri binary path detection
- 🌐 Cross-platform support (Windows, Linux, macOS)
- 🔗 Full Tauri API access via `browser.tauri.execute()`
- 🧩 Mocking support for Tauri's invoke API
- 📊 Backend and frontend log capture
- 🖥️ Multiremote testing support
- 🏃 Per-worker driver spawning for parallel testing
- 🌍 Browser mode — test the Tauri frontend in plain Chrome against a Vite dev server, no Tauri binary or driver required

## Installation

Install the service via npm:

```bash
npm install --save-dev @wdio/tauri-service
```

Or with pnpm:

```bash
pnpm add -D @wdio/tauri-service
```
~~~~~

## Platform Support

(lines 87-103 of the source file)

~~~~~
## Platform Support

| Platform | Supported | Driver Providers | Notes |
|----------|-----------|------------------|-------|
| **Windows** | ✅ Yes | `embedded`, `external`, `crabnebula` | `external` auto-manages the Edge WebDriver |
| **Linux** | ✅ Yes | `embedded`, `external`, `crabnebula` | `external` requires WebKitWebDriver |
| **macOS** | ✅ Yes | `embedded`, `crabnebula` | Native via embedded, or CrabNebula |

See [Platform Support](./docs/platform-support.md) for detailed information including distribution support and troubleshooting.

> **Choosing a driver provider** (see [ADR 0001](https://github.com/webdriverio/desktop-mobile/blob/main/docs/adr/0001-driver-provider-naming.md) for the naming):
> - **`embedded`** (default, all platforms) — WebDriver runs inside your app; no external driver needed
> - **`external`** — a separate `tauri-driver` process; Windows/Linux only
> - **`crabnebula`** — CrabNebula's cross-platform driver; requires a subscription (CN_API_KEY for macOS)
>
> `driverProvider: 'official'` is a deprecated alias for `'external'` and will be removed in v2.
~~~~~
