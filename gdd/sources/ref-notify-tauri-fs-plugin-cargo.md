---
source: https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/fs/Cargo.toml
date: 2026-12-08
---

Verbatim excerpt of the Tauri fs plugin manifest (v2 branch; crates.io tauri-plugin-fs 2.8.0 published 2026-11-30): the 'watch' feature is built on notify + notify-debouncer-full.

```toml
[package]
name = "tauri-plugin-fs"
version = "2.8.0"
description = "Access the file system."
# ...
# TODO: Remove `serialization-compat-6` in v3
notify = { version = "9", optional = true, features = [
  "serde",
  "serialization-compat-6",
] }
notify-debouncer-full = { version = "0.8", optional = true }
[features]
watch = ["notify", "notify-debouncer-full"]
```
