---
source: https://github.com/notify-rs/notify/blob/main/notify/src/fsevent.rs
date: 2026-12-08
---

Verbatim excerpts of notify's FSEvents backend (main branch): module docs on event translation, dropped-event handling, and stream creation flags.

```rust
//! Watcher implementation for Darwin's FSEvents API
//!
//! The FSEvents API provides a mechanism to notify clients about directories they ought to re-scan
//! in order to keep their internal data structures up-to-date with respect to the true state of
//! the file system. (For example, when files or directories are created, modified, or removed.) It
//! sends these notifications "in bulk", possibly notifying the client of changes to several
//! directories in a single callback.
//!
//! For more information see the [FSEvents API reference][ref].
//!
//! # Event translation
//!
//! A single FSEvents notification can contain several flags and produce multiple [`Event`]s.
//! Creation and removal flags map to [`EventKind::Create`] and [`EventKind::Remove`], using
//! file or directory kinds when FSEvents supplies that information. Content changes map to
//! [`DataChange::Content`]; metadata flags map to [`MetadataKind::Any`],
//! [`MetadataKind::Ownership`], [`MetadataKind::Extended`], or [`MetadataKind::Other`]
//! (Finder information).
//!
//! Renames use [`RenameMode::Any`], since FSEvents does not pair the old and new paths.
//! A root-change notification carries `info = "root changed"` and is translated as a removal
//! when the removal flag is set, or as [`RenameMode::From`] when only the rename flag is set.
//! Without either hint, it is reported as [`RemoveKind::Any`]. Mount and unmount notifications
//! become [`CreateKind::Other`] and [`RemoveKind::Other`], both with `info = "mount"`.
//!
//! `MustScanSubDirs` produces an [`EventKind::Other`] event with [`Flag::Rescan`]. When supplied,
//! the reason is preserved as `info = "rescan: user dropped"` or `"rescan: kernel dropped"`.
//! Historical-completion notifications (`HistoryDone`) are ignored.
//! Clone flags add `info = "is: clone"` unless the event already has an information attribute;
//! events marked as originating in this process carry its process ID.
//!
//! [ref]: https://developer.apple.com/library/mac/documentation/Darwin/Reference/FSEvents_Ref/
// ...
    };

    // FSEvents provides two possible hints as to why events were dropped,
    // however documentation on what those mean is scant, so we just pass them
    // through in the info attr field. The intent is clear enough, and the
    // additional information is provided if the user wants it.
    if flags.contains(StreamFlags::MUST_SCAN_SUBDIRS) {
        let e = Event::new(EventKind::Other).set_flag(Flag::Rescan);
        emit_event(if flags.contains(StreamFlags::USER_DROPPED) {
            e.set_info("rescan: user dropped")
        } else if flags.contains(StreamFlags::KERNEL_DROPPED) {
            e.set_info("rescan: kernel dropped")
        } else {
            e
        });
    }

// ...
        });
    }

    // FSEvents provides no mechanism to associate the old and new sides of a
    // rename event.
    // Avoid emitting duplicate events around a root change by checking `root_changed`.
    if flags.contains(StreamFlags::ITEM_RENAMED) && !root_changed {
        emit_event(Event::new(EventKind::Modify(ModifyKind::Name(
            RenameMode::Any,
        ))));
    }

    // This is only described as "metadata changed", but it may be that it's
    // only emitted for some more precise subset of events... if so, will need
    // amending, but for now we have an Any-shaped bucket to put it in.
// ...
        event_handler: Arc<Mutex<dyn EventHandler>>,
        event_kinds: EventKindMask,
        latency: cf::CFTimeInterval,
    ) -> Result<Self> {
        Ok(FsEventWatcher {
            since_when: None,
            latency,
            flags: fs::kFSEventStreamCreateFlagFileEvents
                | fs::kFSEventStreamCreateFlagNoDefer
                | fs::kFSEventStreamCreateFlagWatchRoot,
            event_handler,
            runloop: None,
```
