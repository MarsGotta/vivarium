---
source: https://github.com/tauri-apps/tauri-docs/blob/v2/src/content/docs/develop/Tests/index.mdx
date: 2026-12-08
---

# Tauri v2 docs: Tests overview (rendered at https://v2.tauri.app/develop/tests/)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Tests

(lines 1-23 of the source file)

~~~~~
---
title: Tests
description: Techniques for testing inside and outside the Tauri runtime
sidebar:
  order: 10
  label: Overview
i18nReady: true
---

Tauri offers support for both unit and integration testing utilizing a mock runtime. Under the mock runtime, native
webview libraries are not executed. [See more about the mock runtime here].

Tauri also provides support for end-to-end testing utilizing the WebDriver protocol. [WebdriverIO Tauri testing]
supports Windows, Linux, and macOS; the WebDriver protocol can also be driven directly on Windows and Linux, as macOS
provides no desktop WebDriver client. [See more about WebDriver support here].

We offer [tauri-action] to help run GitHub actions, but any sort of CI/CD runner can be used with Tauri as long as each
platform has the required libraries installed to compile against.

[See more about the mock runtime here]: /develop/tests/mocking/
[See more about WebDriver support here]: /develop/tests/webdriver/
[tauri-action]: https://github.com/tauri-apps/tauri-action
[webdriverio tauri testing]: https://webdriver.io/docs/desktop-testing/tauri
~~~~~
