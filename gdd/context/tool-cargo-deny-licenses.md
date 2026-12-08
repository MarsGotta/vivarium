---
source: https://github.com/EmbarkStudios/cargo-deny/blob/main/docs/src/checks/licenses/cfg.md
date: 2026-12-08
---

# cargo-deny [licenses]

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Licenses section

(lines 1-30 of the source file)

~~~~~
# The `[licenses]` section

Contains all of the configuration for `cargo deny check license`.

## Example

```toml
{{#include ../../../../tests/cfg/licenses.toml}}
```

## SPDX Identifiers

All identifiers used in the license configuration section are expected to be valid SPDX v2.1 short identifiers, either from version 3.11 of the [SPDX License List](https://spdx.org/licenses/), or use a custom identifier by prefixing it with `LicenseRef-`.

```toml
allow = [
    # The Apache license identifier
    "Apache-2.0",
    # A custom license identifier
    "LicenseRef-Embark-Custom",
]

# Custom license refs can be specified for crates which don't use a license
# in the SPDX list
[[licenses.clarify]]
crate = "a-crate"
expression = "LicenseRef-Embark-Custom"
license-files = [
    { path = "LICENSE", hash = 0x001c7e6c },
]
~~~~~
