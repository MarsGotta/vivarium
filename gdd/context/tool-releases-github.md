---
source: https://api.github.com/repos/
date: 2026-12-08
---

# GitHub releases and repository status snapshot

Retrieved 2026-12-08 by GitHub REST API (`gh api`, authenticated); for monorepos such as tauri-apps/tauri and nextest-rs/nextest the newest tags may belong to sibling packages. Excerpts below are verbatim; only the headings and the line references are added.

actions/runner-images publishes image builds as prereleases; its rows only show repository status.

## Per repository: GET /repos/<owner>/<repo> and /repos/<owner>/<repo>/releases

~~~~~
repo: tauri-apps/tauri
  archived: False  license(spdx): Apache-2.0  pushed_at: 2026-12-08T06:22:05Z
  release: tauri-v2.13.0  published_at: 2026-11-28T13:31:09Z
  release: tauri-utils-v2.11.0  published_at: 2026-11-28T11:48:36Z
  release: tauri-runtime-wry-v2.13.0  published_at: 2026-11-28T11:50:31Z

repo: gitleaks/gitleaks
  archived: False  license(spdx): MIT  pushed_at: 2026-11-25T04:13:57Z
  release: v8.30.1  published_at: 2026-03-21T02:17:58Z
  release: v8.30.0  published_at: 2025-11-26T16:31:23Z
  release: v8.29.1  published_at: 2025-11-19T21:18:33Z

repo: betterleaks/betterleaks
  archived: False  license(spdx): MIT  pushed_at: 2026-12-08T14:52:55Z
  release: v1.10.1  published_at: 2026-11-12T16:40:13Z
  release: v1.10.0  published_at: 2026-11-04T20:33:19Z
  release: v1.9.0  published_at: 2026-09-29T20:08:06Z
  newest prerelease: v2.0.0-rc.18  published_at: 2026-12-07T20:11:39Z

repo: google/osv-scanner
  archived: False  license(spdx): Apache-2.0  pushed_at: 2026-12-08T04:31:46Z
  release: v2.7.1  published_at: 2026-11-09T04:15:04Z
  release: v2.7.0  published_at: 2026-10-12T01:32:07Z
  release: v2.6.0  published_at: 2026-09-14T02:55:16Z
  newest prerelease: v2.0.0-rc1  published_at: 2025-03-10T00:08:08Z

repo: zizmorcore/zizmor
  archived: False  license(spdx): MIT  pushed_at: 2026-12-08T04:52:52Z
  release: v1.33.1  published_at: 2026-11-22T22:36:57Z
  release: v1.33.0  published_at: 2026-11-22T16:41:08Z
  release: v1.32.0  published_at: 2026-11-02T23:57:55Z
  newest prerelease: v1.30.0-rc2  published_at: 2026-10-15T23:01:25Z

repo: rhysd/actionlint
  archived: False  license(spdx): MIT  pushed_at: 2026-07-16T06:05:57Z
  release: v1.7.12  published_at: 2026-03-30T17:49:21Z
  release: v1.7.11  published_at: 2026-02-14T11:41:11Z
  release: v1.7.10  published_at: 2025-12-30T16:30:39Z

repo: suzuki-shunsuke/pinact
  archived: False  license(spdx): MIT  pushed_at: 2026-12-08T07:51:32Z
  release: v5.0.2  published_at: 2026-10-25T14:07:24Z
  release: v5.0.1  published_at: 2026-10-22T02:39:19Z
  release: v5.0.0  published_at: 2026-09-12T04:54:28Z
  newest prerelease: v4.1.1-0  published_at: 2026-07-24T00:34:52Z

repo: nextest-rs/nextest
  archived: False  license(spdx): Apache-2.0  pushed_at: 2026-12-08T04:57:34Z
  release: nextest-runner-0.130.0  published_at: 2026-11-13T20:53:54Z
  release: cargo-nextest-0.9.152  published_at: 2026-11-13T22:31:46Z
  release: nextest-runner-0.129.0  published_at: 2026-11-02T23:44:35Z
  newest prerelease: cargo-nextest-0.9.152-b.1  published_at: 2026-11-13T21:17:08Z

repo: sourcefrog/cargo-mutants
  archived: False  license(spdx): MIT  pushed_at: 2026-10-19T15:43:07Z
  release: v27.1.0  published_at: 2026-06-02T15:17:34Z
  release: v27.0.0  published_at: 2026-03-07T15:48:57Z
  release: v26.2.0  published_at: 2026-02-01T06:10:48Z
  newest prerelease: v25.2.2-pre2  published_at: 2025-07-19T02:15:44Z

repo: EmbarkStudios/cargo-deny
  archived: False  license(spdx): Apache-2.0  pushed_at: 2026-12-08T11:10:01Z
  release: 0.22.3  published_at: 2026-12-03T09:23:53Z
  release: 0.22.2  published_at: 2026-11-27T15:37:43Z
  release: 0.22.1  published_at: 2026-11-24T16:13:07Z

repo: regexident/cargo-modules
  archived: False  license(spdx): MPL-2.0  pushed_at: 2026-12-01T01:27:43Z
  (no GitHub releases published; versions come from the registry)

repo: terryyin/lizard
  archived: False  license(spdx): NOASSERTION  pushed_at: 2026-12-07T10:07:19Z
  release: 1.26.0  published_at: 2026-11-10T23:13:10Z
  release: 1.25.0  published_at: 2026-11-02T08:06:18Z
  release: 1.24.3  published_at: 2026-10-24T09:31:29Z

repo: stryker-mutator/stryker-js
  archived: False  license(spdx): Apache-2.0  pushed_at: 2026-12-07T22:47:13Z
  release: v10.1.1  published_at: 2026-10-23T19:14:24Z
  release: v10.1.0  published_at: 2026-10-23T18:12:27Z
  release: v10.0.0  published_at: 2026-08-14T16:46:21Z

repo: webdriverio/desktop-mobile
  archived: False  license(spdx): MIT  pushed_at: 2026-12-08T16:37:17Z
  release: wdio-electrobun-service@v0.1.0  published_at: 2026-06-19T17:53:43Z
  release: wdio-tauri-service@v1.0.0  published_at: 2026-05-03T20:23:17Z
  release: wdio-tauri-plugin@v1.0.0  published_at: 2026-05-03T20:25:04Z

repo: kimen-dev/kimen
  archived: False  license(spdx): Apache-2.0  pushed_at: 2026-12-08T16:43:21Z
  release: v0.10.0  published_at: 2026-12-08T12:28:51Z
  release: v0.9.0  published_at: 2026-12-02T11:14:28Z
  release: v0.8.0  published_at: 2026-12-01T13:34:01Z

repo: actions/runner-images
  archived: False  license(spdx): MIT  pushed_at: 2026-12-08T16:12:01Z
  release: win25-vs2026/20261129.326  published_at: 2026-12-01T19:12:10Z
  release: win11-vs2026-arm64/20261127.230  published_at: 2026-12-01T18:21:01Z
  release: win25/20261129.346  published_at: 2026-11-30T16:56:13Z
  newest prerelease: xcode-27-arm64/20261207.0423  published_at: 2026-12-08T12:48:46Z
~~~~~
