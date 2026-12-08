---
source: https://github.com/webdriverio/desktop-mobile/blob/main/packages/tauri-service/docs/quick-start.md
date: 2026-12-08
---

# @wdio/tauri-service main branch (2.0.0-next): quick start and CI example

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

The `main` branch documents the 2.0.0 line, published only as `2.0.0-next.1` (npm tag `next`) on 2026-12-08. Use it as a preview, not as the stable reference.

## Adding the plugins

(lines 73-133 of the source file)

~~~~~
## Adding the Plugins

Your app needs two plugins: `tauri-plugin-wdio`, for mocking, `execute` and log capture, and `tauri-plugin-wdio-webdriver`, the WebDriver server the default `embedded` provider connects to. The WebDriver server plugin is only registered in debug builds, so release builds never start it. `tauri-plugin-wdio` is registered in every build, so the builds you ship include it. To leave it out, see [Should I Include the Plugin in Production?](./plugin-setup.md#should-i-include-the-plugin-in-production).

1. Add both to `src-tauri/Cargo.toml`:

   ```toml
   [dependencies]
   tauri-plugin-wdio = "2"
   tauri-plugin-wdio-webdriver = "2"
   ```

2. Register them on the app's builder, in `src-tauri/src/lib.rs`:

   ```rust
   let builder = tauri::Builder::default().plugin(tauri_plugin_wdio::init());

   #[cfg(debug_assertions)]
   let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
   ```

   `tauri_plugin_wdio_webdriver::init()` starts its WebDriver server only when the app is launched with `TAURI_WEBDRIVER_PORT` set. The service sets it, so `tauri dev` opens no port.

3. Allow them in `src-tauri/capabilities/default.json`:

   ```json
   {
     "permissions": [
       "core:default",
       "wdio:default",
       "wdio-webdriver:default"
     ]
   }
   ```

4. Set `app.withGlobalTauri` to `true` in `src-tauri/tauri.conf.json`.

5. Install the frontend plugin and import it at the top of your frontend's entry point, such as `src/main.ts`:

   ```bash
   npm install @wdio/tauri-plugin
   ```

   ```typescript
   import '@wdio/tauri-plugin';
   ```

[Plugin Setup](./plugin-setup.md) covers each step in more detail.

## Building the Tauri App

Test a debug build: the WebDriver server plugin is only registered in debug builds, so a release build can't start a session with the default `embedded` provider.

```bash
npm run tauri build -- --debug
```

The binary is at `src-tauri/target/debug/my-app` (`my-app.exe` on Windows), named after your app in `Cargo.toml`.

A release build works with the `external` provider, and with `crabnebula` on Windows and Linux. To test a release build with `embedded`, register the WebDriver plugin behind a feature flag instead, as [Plugin Setup](./plugin-setup.md#should-i-include-the-plugin-in-production) shows for `tauri-plugin-wdio`.
~~~~~

## CI/CD integration

(lines 283-322 of the source file)

~~~~~
### CI/CD Integration

Example GitHub Actions workflow:

```yaml
name: E2E Tests
on: [ push, pull_request ]

jobs:
  test:
    strategy:
      fail-fast: false
      matrix:
        os: [ ubuntu-latest, windows-latest, macos-latest ]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v7
      - uses: actions/setup-node@v7
        with:
          node-version: "22"
      - uses: dtolnay/rust-toolchain@stable

      - name: Install Linux dependencies
        if: runner.os == 'Linux'
        run: |
          sudo apt-get update
          sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev xvfb

      - name: Install dependencies
        run: npm install

      - name: Build Tauri app
        run: npm run tauri build -- --debug

      - name: Run tests
        run: npm run test:e2e
```

On WebdriverIO v9, the Linux tests also need `xvfb-run`; see [Linux Without a Display](#linux-without-a-display).
~~~~~
