---
source: https://github.com/notify-rs/notify/issues/240
date: 2026-12-08
---

Read through a web-fetch tool; quoted fragments are verbatim as returned, the rest is the tool's summary.

- Title: "Events not delivered until a file is closed on macOS." (#240). Opened January 6, 2020. Environment: macOS 10.15.2, notify 4.0.14, APFS. Still open; labels A-bug, os-mac.
- Report: a program writing to a file every second; events "only noticed by notify's FSEventsWatcher every 10 seconds, when the file is closed and reopened."
- Reporter follow-up (January 7, 2020): "Apparently, this is expected behavior from the FSEvents API; it's just not clear from Apple's documentation." and "This issue will be resolved by creating a backend that uses kqueues."
- April 24, 2026 comment (per summary): suggests kqueue on Darwin with `EVFILT_VNODE` and `NOTE_WRITE`, which fires on each write.
