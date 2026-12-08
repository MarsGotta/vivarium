---
source: https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.13.0
date: 2026-12-08
---

# tauri v2.13.0 release (2026-11-28T13:31:09Z)

Retrieved 2026-12-08 by GitHub REST API (`gh api repos/tauri-apps/tauri/releases/tags/tauri-v2.13.0`). Excerpts below are verbatim; only the headings and the line references are added.

published_at: 2026-11-28T13:31:09Z. The release body opens with a cargo-audit report (omitted).

## Changelog head

(lines 68-79 of the source file)

~~~~~
## [2.13.0]

### New Features

- [`df7c8a8a1`](https://www.github.com/tauri-apps/tauri/commit/df7c8a8a13943219f636f4487b9cfc903c0fdf8e) ([#16647](https://www.github.com/tauri-apps/tauri/pull/16647) by [@lucasfernog](https://www.github.com/tauri-apps/tauri/../../lucasfernog)) Added `RunEvent::ActivityRequested` on Android, emitted when the system creates an activity that is not attached to a window, for instance when the app is launched again while a foreground service kept its process alive. Pass its `activity_id` to the new `WebviewWindowBuilder::activity_id` (or `WindowBuilder::activity_id`) to attach a window to that activity.
- [`337565435`](https://www.github.com/tauri-apps/tauri/commit/3375654358f8168c691650118a6846e1948ab62c) ([#16548](https://www.github.com/tauri-apps/tauri/pull/16548) by [@wdceng](https://www.github.com/tauri-apps/tauri/../../wdceng)) On Android, Tauri's back callback is now enabled only while the webview can go back or a `back-button` listener is registered. At the first page the system handles back itself, so Android 16 plays its predictive back-to-home animation. Plugins get `Plugin#onWebViewHistoryChanged`.
- [`89caf00bd`](https://www.github.com/tauri-apps/tauri/commit/89caf00bd46c19564b7cb62688a8f3120e9e24e8) ([#16220](https://www.github.com/tauri-apps/tauri/pull/16220) by [@VityaSchel](https://www.github.com/tauri-apps/tauri/../../VityaSchel)) Added `app > androidTauriProtocolHostname` config to serve the Android app from `https://<androidTauriProtocolHostname>` instead of `http(s)://tauri.localhost`, so autofill services can link webview credentials to the app through Digital Asset Links. The other custom protocols keep following `useHttpsScheme`.
- [`74ff201f6`](https://www.github.com/tauri-apps/tauri/commit/74ff201f661a6b29ee95562d00cb0a0dece9eb8d) ([#15965](https://www.github.com/tauri-apps/tauri/pull/15965) by [@aaalloc](https://www.github.com/tauri-apps/tauri/../../aaalloc)) Audio and video elements can now play `asset://` URLs on Linux. The `deb`, `rpm` and `pacman` bundles ship a GStreamer plugin in `/usr/lib/<productName>/gstreamer-1.0`, the `appimage` bundle includes it when `bundle > linux > appimage > bundleMediaFramework` is enabled, and `tauri dev` downloads it to the tools directory, where development binaries load it from. The plugin is downloaded at bundle time.
    
    The plugin is only used when `app > security > assetProtocol > enable` is set. It reads the requested file directly, so media playback is not restricted by `assetProtocol > scope`.
- [`2a7f592c2`](https://www.github.com/tauri-apps/tauri/commit/2a7f592c2481fa72cbae4b55c58bf6ac51190a6b) ([#15326](https://www.github.com/tauri-apps/tauri/pull/15326) by [@oscartbeaumont](https://www.github.com/tauri-apps/tauri/../../oscartbeaumont)) Added `tauri::command_metadata!` and `tauri::ipc::CommandMetadata` to introspect a command's name, documentation, deprecation and argument names.
- [`61a3537e0`](https://www.github.com/tauri-apps/tauri/commit/61a3537e040f1f5feb59a3892f061cef545da2c8) ([#16397](https://www.github.com/tauri-apps/tauri/pull/16397) by [@rudy-07](https://www.github.com/tauri-apps/tauri/../../rudy-07)) Expose `browser_accelerator_keys` on `WebviewBuilder`, `WebviewWindowBuilder`, and `browserAcceleratorKeys` in the window configuration to control default browser shortcuts (such as F5, Ctrl+R, Ctrl+F, Ctrl+P) on Windows.
~~~~~
