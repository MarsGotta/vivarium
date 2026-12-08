---
source: https://github.com/EmbarkStudios/cargo-deny/blob/main/docs/src/checks/bans/cfg.md
date: 2026-12-08
---

# cargo-deny [bans]: deny and wrappers

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## deny / wrappers / reason

(lines 88-114 of the source file)

~~~~~
Determines specific crates that are denied. Each entry uses the same [PackageSpec](../cfg.md#package-specs) as other parts of cargo-deny's configuration.

#### `wrappers`

```toml
deny = [{ crate = "crate-you-don't-want:<=0.7.0", wrappers = ["this-can-use-it"] }]
```

This field allows specific crates to have a direct dependency on the banned crate but denies all transitive dependencies on it.

#### `deny-multiple-versions`

```toml
multiple-versions = 'allow'
deny = [{ crate = "crate-you-want-only-one-version-of", deny-multiple-versions = true }]
```

This field allows specific crates to deny multiple versions of themselves, but allowing or warning on multiple versions for all other crates. This field cannot be set simultaneously with `wrappers`.

#### `deny.reason`

```toml
deny = [{ crate = "package-spec", reason = "the reason this crate is banned"}]
```

This field provides the reason the crate is banned as a string (eg. a simple message or even a url) that is surfaced in diagnostic output so that the user does not have to waste time digging through history or asking maintainers why this is the case.
~~~~~
