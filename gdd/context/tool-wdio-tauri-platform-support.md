---
source: https://github.com/webdriverio/desktop-mobile/blob/wdio-tauri-service%40v1.5.1/packages/tauri-service/docs/platform-support.md
date: 2026-12-08
---

# @wdio/tauri-service v1.5.1: platform support (macOS)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Overview table

(lines 1-14 of the source file)

~~~~~
# Platform Support

Complete guide to platform-specific requirements, limitations, and WebDriver setup for Tauri testing.

## Platform Support Overview

| Platform | Supported | WebDriver | Driver Provider | Setup |
|----------|-----------|-----------|----------------|-------|
| **Windows** | ✅ Yes | Microsoft Edge WebDriver | All (`'embedded'`, `'external'`, `'crabnebula'`) | `'external'` auto-manages the Edge WebDriver |
| **Linux** | ✅ Yes | WebKitWebDriver | All (`'embedded'`, `'external'`, `'crabnebula'`) | `'external'` needs WebKitWebDriver |
| **macOS** | ✅ Yes | Built-in | `'embedded'`, `'crabnebula'` | No external driver needed |

> `'embedded'` is the default on every platform when `driverProvider` is unset. `driverProvider: 'official'` is a deprecated alias for `'external'`. See [ADR 0001](https://github.com/webdriverio/desktop-mobile/blob/main/docs/adr/0001-driver-provider-naming.md).
~~~~~

## macOS

(lines 308-386 of the source file)

~~~~~
## macOS

> **Note:** macOS testing is supported natively via the embedded WebDriver provider. On macOS the service **auto-detects** the embedded provider — no explicit `driverProvider` configuration is needed.

### Embedded Provider (Recommended)

The embedded WebDriver provider uses `tauri-plugin-wdio-webdriver` to provide native macOS support without requiring CrabNebula.

#### Requirements

1. Install `tauri-plugin-wdio-webdriver` in your Tauri app:
   ```bash
   cd src-tauri && cargo add tauri-plugin-wdio-webdriver
   ```

2. Register the plugin in your Rust code (debug builds only):
   ```rust
   fn main() {
       let builder = tauri::Builder::default();

       #[cfg(debug_assertions)]
       let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());

       builder
           .run(tauri::generate_context!())
           .expect("error while running tauri application");
   }
   ```

3. Add permissions in `src-tauri/capabilities/default.json`:
   ```json
   {
     "permissions": [
       "core:default",
       "core:window:default",
       "wdio-webdriver:default"
     ]
   }
   ```

4. Configure WebdriverIO — no explicit `driverProvider` needed on macOS:
   ```typescript
   services: [['@wdio/tauri-service', {
     // driverProvider auto-detected as 'embedded' on macOS
   }]]
   ```

   You can also set it explicitly if you prefer:
   ```typescript
   services: [['@wdio/tauri-service', {
     driverProvider: 'embedded',
   }]]
   ```

#### Advantages

- ✅ No external driver needed (no CrabNebula subscription)
- ✅ Works natively on macOS — auto-detected, zero config
- ✅ Same plugin setup works on Windows and Linux too
- ✅ Simpler CI/CD configuration

See [Plugin Setup](./plugin-setup.md) for detailed setup instructions.

---

### CrabNebula

[CrabNebula](https://crabnebula.dev)'s `@crabnebula/tauri-driver` is a cross-platform alternative that works on Windows, Linux, and macOS. It's a fork of the official tauri-driver with added macOS support via a proprietary WebDriver implementation.

#### Platform Support

| Platform | Supported | Requirements |
|----------|-----------|--------------|
| **Windows** | ✅ Yes | `@crabnebula/tauri-driver` |
| **Linux** | ✅ Yes | `@crabnebula/tauri-driver` + WebKitWebDriver |
| **macOS** | ✅ Yes | `@crabnebula/tauri-driver` + `CN_API_KEY` |

> **Note:** `CN_API_KEY` is only required for macOS. Windows and Linux work without an API key.
~~~~~
