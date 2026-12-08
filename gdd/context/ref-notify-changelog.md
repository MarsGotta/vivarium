---
source: https://github.com/notify-rs/notify/blob/main/notify/CHANGELOG.md
date: 2026-12-08
---

Verbatim excerpts of notify/CHANGELOG.md (main branch).

## unreleased + 9.0.0 (verbatim)
````markdown
## unreleased

- DEPS: upgrade `windows-sys` to 0.101
- FIX: [macOS] an idle `FsEventWatcher` no longer wakes its runloop thread twice a second: `stop()` signals a runloop source that stops the runloop from inside, so the runloop waits without a timeout and a stop sent before it is entered is still not lost [#1127]
- FIX: [macOS] avoid late events for changes made right after the first `watch` [#1120]
- FIX: [inotify, kqueue] keep watching the new entries of a non-recursively watched directory that a recursive watch still covers, when `unwatch` removes another recursive watch above both
- FIX: [inotify] drop the watch below a followed symbolic link that a rename replaces, so the changes of its old target are no longer reported under its path
- FIX: [inotify] keep the watch of a just-recreated path when its parent is also watched

[#1120]: https://github.com/notify-rs/notify/pull/1120
[#1127]: https://github.com/notify-rs/notify/pull/1127

## notify 9.0.0 (2026-11-21)

notify 9 requires Rust 1.91 and works with version 0.8 of both debouncers. For examples and backend-specific changes, see the [v8 to v9 migration guide](../docs/UPGRADING_V8_TO_V9.md).

- `Watcher::update_paths` replaces `Watcher::paths_mut` for batched changes. `Watcher::watched_paths` lists registrations as `WatchedPath` values.
- Event paths preserve the registered path, including relative roots. Watching the same path again replaces its settings.
- `Config` no longer implements `Copy`. Use constructors for `Error` and include a wildcard arm when matching `ErrorKind`.
- `Config::with_event_kinds` filters events by kind. `WatchPathConfig::with_user_data` attaches a caller-supplied ID to events and errors from a watch.
- With the `futures` or `tokio` feature enabled, watchers can use the corresponding unbounded channel sender as an event handler.
- `PollWatcher` reports file writes as data changes and classifies created and removed entries by type.
- Native builds on FreeBSD 14.5 and later select inotify by default. The `freebsd_inotify` feature selects it when cross-compiling for those versions.
````

## macOS-tagged entries across 9.0.0 release candidates and earlier (verbatim lines, extracted)
````markdown
36:- CHANGE: [macOS] return `ErrorKind::WatchStartFailed` instead of `ErrorKind::Generic` when an FSEvents stream cannot be created or started. See the [migration guide](../docs/UPGRADING_V8_TO_V9.md#watch-errors-and-incomplete-recursive-coverage) [#1108]
48:- FIX: [macOS] preserve existing FSEvents watches when a path update exceeds the root limit. See the [migration guide](../docs/UPGRADING_V8_TO_V9.md#watch-errors-and-incomplete-recursive-coverage) [#1098]
49:- FIX: [macOS] filter events predating watch registration when rebuilding the FSEvents stream [#1100]
79:- FIX: [macOS] return an error and release the callback context if FSEvents stream creation fails [#1080]
80:- FIX: [macOS] release the FSEvents stream and its context when spawning the runloop thread fails [#1081]
81:- FIX: [macOS] avoid leaking `CFError` objects when resolving watch paths [#1082]
83:- DOCS: clarify kqueue and FSEvents event details, recursive-watch coverage, and kqueue file descriptor limits [#1062]
111:- FIX: [macOS] preserve pending FSEvents across stream rebuilds when watches are added, removed, or updated in a batch [#993]
112:- PERF: [macOS] keep the FSEvents stream running when rewatching an unchanged path, removing a covered watch, or applying a batch with unchanged stream roots [#1033]
132:- FIX: [macOS] prevent intermittent hangs during rapid watch/unwatch sequences with `FsEventWatcher` [#1013]
135:- PERF: [macOS] avoid restarting the FSEvents stream when adding or updating a watch covered by a recursive ancestor on the same volume; document `Watcher::update_paths` for bulk registration [#988]
137:- PERF: [macOS] find an event's watch by hash, not by scanning [#1022]
140:- FIX: [macOS] deliver FSEvents recovery notifications reported at an ancestor of a watched path as rescan events [#1021]
163:- FEATURE: [macOS] add `Config::with_fsevent_latency` to configure FSEvents stream latency [#930]
165:- FIX: [windows] emit a Remove event when a watched directory is deleted, matching inotify and FSEvents
170:- CHANGE: [macOS] improve FSEvents callback performance by avoiding unnecessary allocations and repeated handler locking
171:- FIX: [macOS] refuse to create FSEvents streams whose combined path count would make macOS close a file descriptor this process owns
172:- CHANGE: [macOS] pass a single FSEvents stream root for watches nested inside another recursive watch on the same volume; a coalesced watch no longer reports a separate root-changed event when it or one of its ancestors is renamed
187:- FIX: replace an existing watch when `watch` is called again for the same path, avoiding duplicate FSEvent paths and leaked Windows watch handles [#708]
196:- FIX: [macOS] annotate FSEvents clone-related events with `info = "is: clone"` [#465]
213:- FIX: [macOS] prevent handler panicking in the FSEvents callback panics [#790]
214:- FIX: [macOS] prevent panicking when path contains non UTF-8 chars [#790]
217:- FIX: [macOS] remove `FSEventsPurgeEventsForDeviceUpToEventId` call [#795]
218:- CHANGE: [macOS] report FSEvents root or ancestor renames, moves, and deletions with `info = "root changed"` [#769] [#785]
236:- CHANGE: [macOS] replace `fsevent-sys` with `objc2-core-foundation` and `objc2-core-services` [#726]
238:- FIX: Fix the bug that `FsEventWatcher` crashes when dealing with empty path [#718]
240:- FIX: Fixed ordering where `FsEventWatcher` emitted `Remove` events non-terminally [#747]
241:- FIX: [macOS] throw `FsEventWatcher` stream start error properly [#733]
325:- FIX: require bitflags only on macos and upgrade the crate [#505]
395:- CHANGE: fsevent: use RenameMode::Any for renaming events [#371]
429:- FIX: Fix selection of RecommendedWatcher for macos_kqueue feature  [#362]
430:- FIX: Turn possible panic into an error in FSEvents backend when file is deleted rapidly [#369]
473:- FIX: Free context when stream is deallocated in `fsevent` [#329]
492:- DEPS: Upgrade fsevent-sys dependency to 4.0 [#322]
493:- CHANGE: Remove dependency on `fsevent`. [#313]
495:- CHANGE: Hide fsevent::{CFRunLoopIsWaiting,callback}, fix clippy lint warnings [#312]
506:- FIX: Don't crash on macos when creating & deleting folders in rapid succession [#303]
512:- HOTFIX: Fix breaking change in fsevent-sys in minor version destroying builds [#316]
````

## Release headings (extracted)
````
## unreleased
## notify 9.0.0 (2026-11-21)
## notify 9.0.0-rc.9 (2026-11-15)
## notify 9.0.0-rc.8 (2026-11-09)
## notify 9.0.0-rc.7 (2026-10-28)
## notify 9.0.0-rc.6 (2026-10-17)
## notify 9.0.0-rc.5 (2026-08-30)
## notify 9.0.0-rc.4 (2026-05-02)
## notify 9.0.0-rc.3 (2026-04-16)
## notify 9.0.0-rc.2 (2026-02-14)
## notify 9.0.0-rc.1 (2026-01-25)
## notify 8.2.0 (2025-08-03)
## notify 8.1.0 (2025-07-03)
## notify 8.0.0 (2025-01-10)
## notify 7.0.0 (2024-10-25)
## notify 6.1.1 (2023-08-21)
````
