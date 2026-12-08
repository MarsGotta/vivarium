---
source: https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/src/cargo-deny/main.rs
date: 2026-12-08
---

# cargo-deny 0.22.3: global arguments in source

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

Confirms that `--manifest-path`, `--config`, `--workspace` and `--exclude` are top-level arguments, given before the `check` subcommand.

## Global graph arguments

(lines 116-131 of the source file)

~~~~~
        cmd.args([
            Arg::new("MANIFEST_PATH").long("manifest-path").help("The path of a Cargo.toml to use as the context for the operation.").long_help("The path of a Cargo.toml to use as the context for the operation.\n\nBy default, the Cargo.toml in the current working directory is used.").value_parser(PathParser).value_hint(clap::ValueHint::FilePath),
            Arg::new("METADATA_PATH").long("metadata-path").help("Path to cargo metadata json.").long_help("Path to cargo metadata json.\n\nBy default we use `cargo metadata` to generate the metadata json, but you can override that behaviour by providing the path to the output of `cargo metadata`.").value_parser(PathParser).value_hint(clap::ValueHint::FilePath),
            Arg::new("CONFIG_PATH").long("config").help("Path to the config to use.").long_help("Path to the config to use.\n\nDefaults to <cwd>/deny.toml if not specified.").value_parser(PathParser).value_hint(clap::ValueHint::FilePath),
            Arg::new("workspace").long("workspace").help("If passed, all workspace packages are used as roots for the crate graph.").long_help("If passed, all workspace packages are used as roots for the crate graph.\n\nAutomatically assumed if the manifest path points to a virtual manifest.\n\nNormally, if you specify a manifest path that is a member of a workspace, that crate will be the sole root of the crate graph, meaning only other workspace members that are dependencies of that workspace crate will be included in the graph. This overrides that behavior to include all workspace members.").action(clap::ArgAction::SetTrue),
            Arg::new("exclude").long("exclude").help("One or more crates to exclude from the crate graph.").long_help("One or more crates to exclude from the crate graph.\n\nNOTE: Unlike cargo, this does not have to be used with the `--workspace` flag.").value_name("CRATE").action(clap::ArgAction::Append),
            Arg::new("target").short('t').long("target").help("One or more platforms to filter crates by.").long_help("One or more platforms to filter crates by.\n\nIf a dependency is target specific, it will be ignored if it does not match 1 or more of the specified targets. This option overrides the top-level `targets = []` configuration value.").value_parser(TargetParser).value_name("CFG").action(clap::ArgAction::Append),
            Arg::new("all-features").long("all-features").help("Activate all available features.").action(clap::ArgAction::SetTrue),
            Arg::new("no-default-features").long("no-default-features").help("Do not activate the `default` feature.").action(clap::ArgAction::SetTrue),
            Arg::new("FEATURES").long("features").help("List of features to activate").value_delimiter(',').action(clap::ArgAction::Append),
            Arg::new("frozen").long("frozen").help("Equivalent to specifying both `--locked` and `--offline`.").action(clap::ArgAction::SetTrue),
            Arg::new("offline").long("offline").help("Run without accessing the network.").long_help("Run without accessing the network.\n\nDisables fetching crates, advisory databases, and std-replacement-data").action(clap::ArgAction::SetTrue),
            Arg::new("locked").long("locked").help("Assert that `Cargo.lock` will remain unchanged.").action(clap::ArgAction::SetTrue),
            Arg::new("exclude-dev").long("exclude-dev").help("Exclude dev-dependencies for workspace crates.").action(clap::ArgAction::SetTrue),
            Arg::new("exclude-unpublished").long("exclude-unpublished").help("Exclude unpublished workspace members from graph roots.").long_help(
                "Exclude unpublished workspace members from graph roots.\n\nWorkspace members are considered unpublished if they they are explicitly marked with `publish = false`.\n\nNote that the excluded workspace members are still used for the initial dependency resolution by cargo, which might affect the exact version of used dependencies.").action(clap::ArgAction::SetTrue),
~~~~~
