---
source: https://github.com/sourcefrog/cargo-mutants/blob/main/book/src/config-file.md
date: 2026-12-08
---

# cargo-mutants config file

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Config file

(lines 1-25 of the source file)

~~~~~
# Config file

Many options for cargo-mutants can be set in a config file. By default, the config file is read from
`.cargo/mutants.toml` in the source tree root.

It's recommended that the config file be checked in to the source tree with values that will
allow developers to run `cargo mutants` with no other options.

`--no-config` can be used to disable reading the configuration file.

`--config FILE` can be used to read configuration from a custom file instead of the default location.
This is useful for having different configurations for different scenarios (e.g., CI/CD, development,
specific testing requirements).

For a full list of keys, see <https://github.com/sourcefrog/cargo-mutants/blob/main/src/config.rs>.

An example config file with detailed comments can be found at
[`examples/custom_config.toml`](https://github.com/sourcefrog/cargo-mutants/blob/main/examples/custom_config.toml).

## Merging config and command-line options

When options are specified in both the config file and the command line, for scalar options, the command line options take precedence.

For options that take a list of values, values from the configuration file are appended
to values from the command line.
~~~~~
