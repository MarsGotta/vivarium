---
source: https://github.com/webdriverio/desktop-mobile/blob/wdio-tauri-service%40v1.5.1/packages/tauri-service/docs/plugin-setup.md
date: 2026-12-08
---

# @wdio/tauri-service 1.5.1: plugin setup (tauri-plugin-wdio, frontend import)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source at tag wdio-tauri-service@v1.5.1. Excerpts below are verbatim; only the headings and the line references are added.

## Overview and requirement

(lines 1-56 of the source file)

~~~~~
# Tauri Plugin Setup

## Overview

The `tauri-plugin-wdio` is a **required** Tauri plugin that enables WebdriverIO testing of Tauri applications. It provides:

- **Execute API** - Run JavaScript code from tests with access to Tauri APIs
- **Mocking Support** - Mock Tauri backend commands for isolated testing
- **Log Forwarding** - Capture console logs from both frontend and backend
- **Invoke Interception** - Enable mocking without backend command modifications

## Two WDIO Plugins

There are two Tauri plugins for WebdriverIO testing:

| Plugin | Package | Purpose | Required |
|--------|---------|---------|----------|
| `tauri-plugin-wdio` | Rust + JS | Execute API, mocking, log forwarding | **Yes** |
| `tauri-plugin-wdio-webdriver` | Rust only | Embedded WebDriver server | Only for embedded provider |

### When You Need Each

- **`tauri-plugin-wdio`** - Always required for:
  - Executing JavaScript in the frontend (`browser.tauri.execute()`)
  - Mocking Tauri commands (`browser.tauri.mock()`)
  - Capturing frontend and backend logs

- **`tauri-plugin-wdio-webdriver`** - Required when using the embedded driver provider:
  - Provides built-in WebDriver HTTP server
  - Eliminates need for external tauri-driver
  - Enables native macOS testing without CrabNebula
  - Used whenever the `embedded` provider is active — the default on every platform when `driverProvider` is unset

## Why Is It Required?

The `@wdio/tauri-service` explicitly checks for the plugin and will fail if it's not available:

```
Error: Tauri plugin not available. Make sure @wdio/tauri-plugin is installed and registered in your Tauri app.
```

### What Works Without the Plugin

Only basic WebDriver operations work without the plugin:
- Element interactions (click, type, etc.)
- Navigation and page access
- Basic WebDriver commands

### What Requires the Plugin

All advanced testing features require the plugin:
- ✅ `browser.tauri.execute()` - Execute JavaScript with Tauri APIs
- ✅ `browser.tauri.mock()` - Mock backend commands
- ✅ All mocking operations
- ✅ Console log capture
- ✅ Backend log forwarding
~~~~~

## Enable global Tauri API and import frontend plugin

(lines 120-160 of the source file)

~~~~~
### Step 4: Enable Global Tauri API

Make sure `withGlobalTauri` is enabled in `src-tauri/tauri.conf.json`:

```json
{
  "app": {
    "withGlobalTauri": true,
    "windows": [
      {
        "title": "My App",
        "width": 800,
        "height": 600
      }
    ],
    "security": {
      "capabilities": ["default"]
    }
  }
}
```

### Step 5: Import Frontend Plugin

Import the frontend plugin in your main frontend entry file (usually `index.html` or `main.ts`):

**In HTML:**
```html
<script type="module">
  import '@wdio/tauri-plugin';
</script>
```

**In TypeScript/JavaScript:**
```typescript
import '@wdio/tauri-plugin';
```

This import must happen **before** your tests run. The plugin auto-initializes on import and sets up:
- `window.wdioTauri` API
- Console forwarding
~~~~~
