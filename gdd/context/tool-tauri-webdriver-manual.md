---
source: https://github.com/tauri-apps/tauri-docs/blob/v2/src/content/docs/develop/Tests/WebDriver/manual-setup.mdx
date: 2026-12-08
---

# Tauri v2 docs: driving tauri-driver directly

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Manual setup

(lines 1-30 of the source file)

~~~~~
---
title: Manual setup
description: Driving tauri-driver directly without the WebdriverIO Tauri service
sidebar:
  order: 15
i18nReady: true
---

import { LinkCard, CardGrid } from '@astrojs/starlight/components';

This page covers driving [`tauri-driver`] directly, without the [`@wdio/tauri-service`]. Reach for it if you are not
using Node.js, prefer [Selenium], or are integrating WebDriver into a custom test harness. For most projects the service
is the easier path — it automates everything below and additionally supports macOS. See the [WebDriver overview] to get
started with it.

When driving `tauri-driver` directly, only Windows and Linux are supported on desktop, as macOS has no WKWebView driver
tool available. iOS and Android work through Appium 2, but the process is not currently streamlined.

## System Dependencies

Install the latest [`tauri-driver`] or update an existing installation by running:

```shell
cargo install tauri-driver --locked
```

Because we currently utilize the platform's native [WebDriver] server, there are some requirements for running
[`tauri-driver`] on supported platforms.

### Linux
~~~~~
