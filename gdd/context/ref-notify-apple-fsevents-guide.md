---
source: https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/FSEvents_ProgGuide/UsingtheFSEventsFramework/UsingtheFSEventsFramework.html
date: 2026-12-08
---

Apple File System Events Programming Guide (archived documentation), "Using the File System Events API". Read through a web-fetch tool; the quotes below are verbatim as returned.

Section "Handling Events":
> "If an event in a directory occurs at about the same time as one or more events in a subdirectory of that directory, the events may be coalesced into a single event."

> "In this case, you will receive an event with the `kFSEventStreamEventFlagMustScanSubDirs` flag set. When you receive such an event, you must recursively rescan the path listed in the event. The additional changes are not necessarily in an immediate child of the listed path."

> "In either case, you must do a full scan of any directories that you are monitoring because there is no way to determine what may have changed."

> "When an event is dropped, the `kFSEventStreamEventFlagMustScanSubDirs` flag is also set. Thus, it is not necessary to explicitly check for the dropped event flags when determining whether to perform a full rescan of a path."

Section "Creating an Event Stream":
> "Because disks can be modified by computers running earlier versions of OS X (or potentially other operating systems), you should treat the events list as advisory rather than a definitive list of all changes to the volume."

Section "Building a Directory Hierarchy Snapshot":
> "Because of the inherently non-deterministic latency in any notification mechanism on a multitasking operating system, it may not always be obvious whether the action that triggered an event occurred before or after a nested subdirectory was scanned."

Not covered on this page (per the fetch): `kFSEventStreamCreateFlagFileEvents` reliability, whether flags are cumulative, and how renames pair old/new paths.
