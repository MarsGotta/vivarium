---
source: https://crates.io/api/v1/crates/
date: 2026-12-08
---

# crates.io registry snapshot (Rust tools and crates)

Retrieved 2026-12-08 by crates.io API (one GET per crate); field values copied as returned, newest three non-yanked versions listed. Excerpts below are verbatim; only the headings and the line references are added.

`rust_version` is the crate's declared MSRV.

## Per crate: GET https://crates.io/api/v1/crates/<name>

~~~~~
crate: tauri
  max_stable_version: 2.13.0
  updated_at: 2026-11-28T13:31:05.153435Z
  repository: https://github.com/tauri-apps/tauri
  - num: 2.13.0  created_at: 2026-11-28T13:31:05.153435Z  license: Apache-2.0 OR MIT  rust_version: 1.92
  - num: 2.12.7  created_at: 2026-11-18T12:37:28.432712Z  license: Apache-2.0 OR MIT  rust_version: 1.90
  - num: 2.12.6  created_at: 2026-11-16T12:43:45.810143Z  license: Apache-2.0 OR MIT  rust_version: 1.90

crate: tauri-cli
  max_stable_version: 2.13.0
  updated_at: 2026-11-28T13:33:43.226281Z
  repository: https://github.com/tauri-apps/tauri
  - num: 2.13.0  created_at: 2026-11-28T13:33:43.226281Z  license: Apache-2.0 OR MIT  rust_version: 1.92
  - num: 2.12.6  created_at: 2026-11-18T12:39:36.714564Z  license: Apache-2.0 OR MIT  rust_version: 1.90
  - num: 2.12.5  created_at: 2026-11-16T12:45:56.540669Z  license: Apache-2.0 OR MIT  rust_version: 1.90

crate: tauri-build
  max_stable_version: 2.8.0
  updated_at: 2026-11-28T13:29:48.813839Z
  repository: https://github.com/tauri-apps/tauri
  - num: 2.8.0  created_at: 2026-11-28T13:29:48.813839Z  license: Apache-2.0 OR MIT  rust_version: 1.92
  - num: 2.7.6  created_at: 2026-11-18T12:36:19.064737Z  license: Apache-2.0 OR MIT  rust_version: 1.90
  - num: 2.7.5  created_at: 2026-11-16T12:42:34.790614Z  license: Apache-2.0 OR MIT  rust_version: 1.90

crate: tauri-driver
  max_stable_version: 2.2.0
  updated_at: 2026-11-28T13:33:54.264535Z
  repository: https://github.com/tauri-apps/tauri
  - num: 2.2.0  created_at: 2026-11-28T13:33:54.264535Z  license: Apache-2.0 OR MIT  rust_version: 1.92
  - num: 3.0.0-alpha.1  created_at: 2026-09-26T21:14:59.544344Z  license: Apache-2.0 OR MIT  rust_version: 1.95
  - num: 2.1.0  created_at: 2026-09-26T16:46:36.598729Z  license: Apache-2.0 OR MIT  rust_version: 1.90

crate: cargo-nextest
  max_stable_version: 0.9.152
  updated_at: 2026-11-13T22:33:23.173880Z
  repository: https://github.com/nextest-rs/nextest
  - num: 0.9.152  created_at: 2026-11-13T22:33:23.173880Z  license: Apache-2.0 OR MIT  rust_version: 1.91
  - num: 0.9.152-b.1  created_at: 2026-11-13T21:18:38.322103Z  license: Apache-2.0 OR MIT  rust_version: 1.91
  - num: 0.9.151  created_at: 2026-11-03T00:02:40.946393Z  license: Apache-2.0 OR MIT  rust_version: 1.91

crate: cargo-deny
  max_stable_version: 0.22.3
  updated_at: 2026-12-03T09:23:25.251245Z
  repository: https://github.com/EmbarkStudios/cargo-deny
  - num: 0.22.3  created_at: 2026-12-03T09:23:25.251245Z  license: MIT OR Apache-2.0  rust_version: 1.95.0
  - num: 0.22.2  created_at: 2026-11-27T15:37:04.210551Z  license: MIT OR Apache-2.0  rust_version: 1.95.0
  - num: 0.22.1  created_at: 2026-11-24T16:12:39.176768Z  license: MIT OR Apache-2.0  rust_version: 1.95.0

crate: cargo-mutants
  max_stable_version: 27.1.0
  updated_at: 2026-06-02T15:18:24.420387Z
  repository: https://github.com/sourcefrog/cargo-mutants
  - num: 27.1.0  created_at: 2026-06-02T15:18:24.420387Z  license: MIT  rust_version: 1.88
  - num: 27.0.0  created_at: 2026-03-07T15:49:45.699140Z  license: MIT  rust_version: 1.88
  - num: 26.2.0  created_at: 2026-02-01T06:11:35.089587Z  license: MIT  rust_version: 1.88

crate: proptest
  max_stable_version: 1.12.0
  updated_at: 2026-10-10T18:18:05.623491Z
  repository: https://github.com/proptest-rs/proptest
  - num: 1.12.0  created_at: 2026-10-10T18:18:05.623491Z  license: MIT OR Apache-2.0  rust_version: 1.88
  - num: 1.11.0  created_at: 2026-03-24T11:01:38.993611Z  license: MIT OR Apache-2.0  rust_version: 1.85
  - num: 1.10.0  created_at: 2026-02-05T03:10:02.440641Z  license: MIT OR Apache-2.0  rust_version: 1.84

crate: insta
  max_stable_version: 1.49.0
  updated_at: 2026-10-03T01:12:59.795476Z
  repository: https://github.com/mitsuhiko/insta
  - num: 1.49.0  created_at: 2026-10-03T01:12:59.795476Z  license: Apache-2.0  rust_version: 1.66.0
  - num: 1.48.0  created_at: 2026-06-11T14:13:41.200726Z  license: Apache-2.0  rust_version: 1.66.0
  - num: 1.47.2  created_at: 2026-03-30T20:54:05.100283Z  license: Apache-2.0  rust_version: 1.66.0

crate: cargo-insta
  max_stable_version: 1.49.0
  updated_at: 2026-10-03T01:13:13.951469Z
  repository: https://github.com/mitsuhiko/insta
  - num: 1.49.0  created_at: 2026-10-03T01:13:13.951469Z  license: Apache-2.0  rust_version: 1.66.0
  - num: 1.48.0  created_at: 2026-06-11T14:13:59.056637Z  license: Apache-2.0  rust_version: 1.66.0
  - num: 1.47.2  created_at: 2026-03-30T20:54:23.361292Z  license: Apache-2.0  rust_version: 1.66.0

crate: cargo-modules
  max_stable_version: 0.28.0
  updated_at: 2026-10-18T21:16:57.147197Z
  repository: https://github.com/regexident/cargo-modules
  - num: 0.28.0  created_at: 2026-10-18T21:16:57.147197Z  license: MPL-2.0  rust_version: 1.98.0
  - num: 0.27.0  created_at: 2026-08-03T10:16:59.087696Z  license: MPL-2.0  rust_version: 1.95.0
  - num: 0.26.0  created_at: 2026-04-18T21:55:18.177304Z  license: MPL-2.0  rust_version: 1.91.0

crate: zizmor
  max_stable_version: 1.33.1
  updated_at: 2026-11-22T22:18:39.033769Z
  repository: https://github.com/zizmorcore/zizmor
  - num: 1.33.1  created_at: 2026-11-22T22:18:39.033769Z  license: MIT  rust_version: None
  - num: 1.33.0  created_at: 2026-11-22T16:33:58.534593Z  license: MIT  rust_version: None
  - num: 1.32.0  created_at: 2026-11-02T23:23:42.759677Z  license: MIT  rust_version: None
~~~~~
