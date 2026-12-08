---
source: https://github.com/notify-rs/notify/blob/main/notify-debouncer-full/src/lib.rs
date: 2026-12-08
---

Verbatim crate-level documentation of notify-debouncer-full 0.8.0 (main branch; renders on https://docs.rs/notify-debouncer-full/latest/).

```rust
//! A debouncer for [notify] that is optimized for ease of use.
//!
//! * Matches `Rename` `From`/`To` events and merges rename chains
//! * Updates paths of queued events when files are renamed
//! * Emits renames before events that reuse their source paths
//! * Emits `Remove` for the source if a renamed file is deleted or replaced before delivery
//! * Optionally keeps track of the file system IDs all files and stitches rename events together (macOS FS Events, Windows)
//! * Emits only one `Remove` event when deleting a directory (inotify)
//! * Doesn't emit duplicate create events
//! * Doesn't emit `Modify` events after a `Create` event
//!
//! # Installation
//!
//! ```toml
//! [dependencies]
//! notify-debouncer-full = "0.8.0"
//! ```
//!
//! In case you want to select specific features of notify,
//! specify notify as dependency explicitly in your dependencies.
//! Otherwise you can just use the re-export of notify from debouncer-full.
//!
//! ```toml
//! notify-debouncer-full = "0.8.0"
//! notify = { version = "9.0.0", features = ["serde"] }
//! ```
//!
//! # Examples
//!
//! ```rust,no_run
//! # use std::path::Path;
//! # use std::time::Duration;
//! use notify_debouncer_full::{notify::*, new_debouncer, DebounceEventResult};
//!
//! // Select recommended watcher for debouncer.
//! // Using a callback here, could also be a channel.
//! let mut debouncer = new_debouncer(Duration::from_secs(2), None, |result: DebounceEventResult| {
//!     match result {
//!         Ok(events) => events.iter().for_each(|event| println!("{event:?}")),
//!         Err(errors) => errors.iter().for_each(|error| println!("{error:?}")),
//!     }
//! }).unwrap();
//!
//! // Add a path to be watched. All files and directories at that path and
//! // below will be monitored for changes.
//! debouncer.watch(".", RecursiveMode::Recursive).unwrap();
//! ```
//!
//! # Features
//!
//! The following crate features can be configured in your Cargo dependency:
//!
//! - `macos_fsevent` (default) enables notify's FSEvents backend on macOS
//! - `freebsd_inotify` enables notify's inotify backend on FreeBSD 14.5+
//!   - inotify is automatically enabled when built natively, this feature is only needed for cross-compilation
//! - `macos_kqueue` enables notify's kqueue backend on macOS
//! - `serde` enables serialization support in notify-types
//! - `web-time` uses `web_time::Instant` for debounced events
//! - `crossbeam-channel`, `flume`, `futures`, and `tokio` enable the corresponding
//!   channel senders as event handlers
//! - `serialization-compat-6` restores notify 6 serialization behavior
//!
//! # Caveats
//!
//! Notify's [known problems](notify#known-problems), including
//! [changes to watched paths](notify#changes-to-watched-paths), also apply to debounced events.
```

Public cache types re-exported (verbatim lines):
```rust
pub use cache::{FileIdCache, NoCache, RecommendedCache, WatchRoot};
pub use file_id_map::FileIdMap;
pub use file_id;
```
