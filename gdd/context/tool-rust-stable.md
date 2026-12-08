---
source: https://static.rust-lang.org/dist/channel-rust-stable.toml
date: 2026-12-08
---

# Rust stable channel manifest (rustc, clippy, rustfmt versions)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

The manifest is the file rustup reads to install `stable`. Only the header and the three package version lines are kept.

## Manifest header and package versions

~~~~~
manifest-version = "2"
date = "2026-11-27"

...
[pkg.rust]
version = "1.100.1 (20ddd0171 2026-11-25)"
...
[pkg.clippy-preview]
version = "0.1.100"
...
[pkg.rustfmt-preview]
version = "1.11.0"
~~~~~
