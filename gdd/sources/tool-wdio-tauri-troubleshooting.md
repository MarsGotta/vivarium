---
source: https://github.com/webdriverio/desktop-mobile/blob/wdio-tauri-service%40v1.5.1/packages/tauri-service/docs/troubleshooting.md
date: 2026-12-08
---

# @wdio/tauri-service v1.5.1: macOS embedded WebDriver not ready

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## macOS: Embedded WebDriver Not Ready

(lines 411-425 of the source file)

~~~~~
### macOS: Embedded WebDriver Not Ready

macOS has no external WebDriver driver, so the `embedded` provider (the default) or `crabnebula` is your only option there. If `tauri-plugin-wdio-webdriver` isn't installed, the embedded server never starts and the service times out waiting for it.

**Solution:** Ensure `tauri-plugin-wdio-webdriver` is installed and registered:

```rust
#[cfg(debug_assertions)]
let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
```

See [Plugin Setup](./plugin-setup.md) for the full setup guide.

---
~~~~~
