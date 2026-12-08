---
source: https://github.com/rust-lang/rustfmt/blob/main/src/bin/main.rs
date: 2026-12-08
---

# rustfmt CLI: the --config-path option

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

Taken from the rustfmt binary source on the `main` branch, because the README does not list every flag. `cargo fmt -- <args>` passes arguments through to rustfmt (see tool-rustfmt.md, CI usage).

## Option definition

(lines 157-161 of the source file)

~~~~~
        "config-path",
        "Recursively searches the given path for the rustfmt.toml config file. If not \
         found reverts to the input file path",
        "[Path for the configuration file]",
    );
~~~~~

## Option parsing

(lines 631-631 of the source file)

~~~~~
        options.config_path = matches.opt_str("config-path").map(PathBuf::from);
~~~~~
