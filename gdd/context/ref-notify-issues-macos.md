---
source: https://github.com/notify-rs/notify/issues?q=is%3Aissue%20state%3Aopen%20macos
date: 2026-12-08
---

Open issues matching "macos" in notify-rs/notify on 2026-12-08, as listed on the GitHub issues page (read through a web-fetch tool; numbers, titles and opened dates as shown on the page).

1. #988: "[Bug]: fsevent: watch() rebuilds the whole stream per path, so adding N paths is O(N^2)". Opened Aug 17, 2026.
2. #626: "Moving subdirectory of recursive watch does not include to and from paths for Modify Name event". Opened Jul 26, 2024.
3. #613: "SQLite database changes are not reported correctly under macOS". Opened Jul 9, 2024.
4. #596: "Using kqueue on mac can result in "Too many open files (os error 24)"". Opened May 19, 2024.
5. #541: "【with tokio】After executing `git checkout .` command and then modifying the file, unable to get response to file changes". Opened Oct 16, 2023.
6. #501: "100% cpu usage when using notify within tokio library". Opened Jul 4, 2023.
7. #500: "Spurious delete event on new file". Opened Jun 25, 2023.
8. #497: "fanotify Support?". Opened Jun 17, 2023.
9. #423: "`Function not implemented (os error 38)` when running on docker in M1 MacOS". Opened Jul 20, 2022.
10. #422: "How can I get the events from the files that are not closed on windows?". Opened Jul 13, 2022.
11. #412: "Large scale watching of paths appears to drop/miss events". Opened Jun 4, 2022.
12. #392: "Feature request: Include produced event PID". Opened Mar 15, 2022.
13. #385: "Rename event notification RenameMode error". Opened Feb 5, 2022.
14. #374: "Mac: `FSEvent` ignores hard links". Opened Dec 13, 2021.
15. #272: "Wrong / duplicate events on macOS ?". Opened Nov 12, 2020.
16. #245: "Hard-linked files return the same path regardless of path modified (linux)". Opened Feb 18, 2020.
17. #240: "Events not delivered until a file is closed on macOS." Opened Jan 6, 2020.
18. #205: "Thread watching debounced events hanging". Opened Jun 14, 2019.
19. #181: "Renaming on OS X yields raw-events that confuse debouncer". Opened Feb 14, 2019.
20. #150: "Debounced events seem to be getting lost". Opened Feb 8, 2018.

Note: #988 is listed as open here, while notify's CHANGELOG (9.0.0-rc series) lists a PERF entry referencing #988 and the crate docs document `Watcher::update_paths` as the batching remedy (see ref-notify-changelog.md, ref-notify-docs.md). The issue state was not re-checked.
