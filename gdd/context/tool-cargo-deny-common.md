---
source: https://github.com/EmbarkStudios/cargo-deny/blob/main/docs/src/cli/common.md
date: 2026-12-08
---

# cargo-deny common CLI options

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Common options

(lines 1-38 of the source file)

~~~~~
# Common options

The subcommands share some common options that can be used before the subcommand.

## Options

### `--manifest-path`

The path to a `Cargo.toml` file which is used as the context for operations.

### `-c, --config <CONFIG>`

Path to the config to use.

Defaults to `<cwd>/deny.toml` if not specified.

### `--metadata-path`

Path to cargo metadata json.

By default we use `cargo metadata` to generate the metadata json, but you can override that behaviour by providing the path to the output of `cargo metadata`.

### `--all-features` (single crate or workspace)

Enables all features when determining which crates to consider. Works for both single crates and workspaces.

### `--no-default-features` (single crate only)

Disables the `default` feature for a crate when determining which crates to consider.

### `--features` (single crate only)

Space-separated list of features to enable when determining which crates to consider.

### `--workspace`

Forces all workspace crates to be used as roots in the crate graph that we operate on, unless they are excluded by other means. By default, if you specify a [virtual manifest](https://doc.rust-lang.org/cargo/reference/manifest.html#virtual-manifest), all crates in the workspace will be used as roots. However, if you specify a normal package manifest somewhere inside a workspace, only that crate will be used as a graph root, and only other workspaces crates it depends on will be included in the graph. If you want to specify a sub-crate in a workspace, but still include all other crates in the workspace, you can use this flag.
~~~~~

## --exclude-dev

(lines 39-42 of the source file)

~~~~~
### `--exclude-dev`

If set to `true`, all `dev-dependencies`, even one for workspace crates, are not included in the crate graph used for any of the checks.
~~~~~
