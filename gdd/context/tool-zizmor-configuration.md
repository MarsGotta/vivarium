---
source: https://github.com/zizmorcore/zizmor/blob/main/docs/configuration.md
date: 2026-12-08
---

# zizmor configuration discovery (--config)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Discovery

(lines 25-45 of the source file)

~~~~~
    `zizmor`'s configuration discovery behavior changed significantly
    in `v1.13.0` and again in `v1.29.0`. See the
    [release notes](./release-notes.md) for details.

`zizmor` discovers configuration files in two conceptually distinct ways:

1. **Global** discovery: when explicitly given a configuration file via
    `--config` or `ZIZMOR_CONFIG`, that file is used for **all** inputs.

    In other words: when a global configuration file is used no other
    configuration files are discovered or loaded, even if they're present
    according to the local discovery rules below.

2. **Local** discovery: when no global configuration file is given, `zizmor`
    looks for configuration files _for each given input_. The rules for this
    discovery are as follows:
    - If the input is within a Git repository, `zizmor` performs directory
      discovery starting (and ending) at the repository root.

        !!! note
~~~~~
