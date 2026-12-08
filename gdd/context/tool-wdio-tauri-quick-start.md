---
source: https://github.com/webdriverio/desktop-mobile/blob/wdio-tauri-service%40v1.5.1/packages/tauri-service/docs/quick-start.md
date: 2026-12-08
---

# @wdio/tauri-service v1.5.1: quick start (macOS, config, running)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## macOS requirement

(lines 52-55 of the source file)

~~~~~
#### macOS

✅ **Supported** - Use the embedded WebDriver provider (`driverProvider: 'embedded'`) for native macOS testing without external dependencies. See [Platform Support](./platform-support.md) for details.
~~~~~

## Install and configure WebdriverIO

(lines 220-276 of the source file)

~~~~~
## WebdriverIO Installation

### 1. Install WebdriverIO

```bash
npm install --save-dev @wdio/cli @wdio/tauri-service
```

### 2. Initialize Configuration

Use the WebdriverIO CLI setup wizard:

```bash
npx wdio config
```

Or manually create `wdio.conf.ts`:

```typescript
export const config = {
  runner: 'local',
  specs: ['./test/specs/**/*.spec.ts'],
  maxInstances: 1,

  // Tauri service configuration
  services: [['@wdio/tauri-service', {
    appBinaryPath: './src-tauri/target/release/my-app.exe', // Adjust for your OS/app name
    driverProvider: 'embedded',  // Default — embedded WebDriver, no external drivers needed
    // driverProvider: 'external',  // Use external tauri-driver (explicit opt-in)
    // driverProvider: 'crabnebula',  // Use CrabNebula (requires paid API key)
  }]],

  // Capabilities
  capabilities: [{
    browserName: 'tauri',
    'tauri:options': {
      application: './src-tauri/target/release/my-app.exe',  // Path to built binary
    },
  }],

  // Logging
  logLevel: 'info',
  bail: 0,
  baseUrl: 'http://localhost:4444',
  waitforTimeout: 10000,
  connectionRetryTimeout: 90000,
  connectionRetryCount: 3,

  // Test configuration
  framework: 'mocha',
  mochaOpts: {
    ui: 'bdd',
    timeout: 60000,
  },
};
```
~~~~~

## Running tests

(lines 316-341 of the source file)

~~~~~
## Running Tests

### Run All Tests

```bash
npx wdio run wdio.conf.ts
```

### Run Specific Test File

```bash
npx wdio run wdio.conf.ts --spec test/specs/example.spec.ts
```

### Run in Watch Mode

```bash
npx wdio run wdio.conf.ts --watch
```

### Run with Debug Logging

```bash
npx wdio run wdio.conf.ts --logLevel debug
```
~~~~~
