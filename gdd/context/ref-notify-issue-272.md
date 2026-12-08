---
source: https://github.com/notify-rs/notify/issues/272
date: 2026-12-08
---

Read through a web-fetch tool; quoted fragments are verbatim as returned, the rest is the tool's summary.

- Title: "Wrong / duplicate events on macOS ?" (#272). Opened November 12, 2020. Environment: macOS Mojave, Rust 1.47.0, notify 5.0.0-pre.4. Still open; labels `A-bug`, `os-mac`; added to the v9 milestone.
- Report: recursive watch; `touch somefile` then `rm somefile`. Expected one Create and one Remove; received two `Create(File)` events for the same path, then `Remove(File)`.
- Comment by PhotonQuantum (November 30, 2021): "It looks like a bug of FSEvent API." and "Sometimes multiple recent events on the same file may get merged into a single event."
- Comment by SteveLauC (April 25, 2025), per the summary: a debounced version of notify removed the duplicate events but also dropped some real events.
- No maintainer explanation in the thread.
