---
source: https://github.com/zizmorcore/zizmor/blob/main/docs/audits.md
date: 2026-12-08
---

# zizmor audit unpinned-uses (rendered at https://docs.zizmor.sh/audits/#unpinned-uses)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## unpinned-uses

(lines 2255-2329 of the source file)

~~~~~
## `unpinned-uses`

| Type             | Examples         | Introduced in | Works offline  | Auto-fixes available | Configurable |
|------------------|------------------|---------------|----------------|--------------------|--------------|
| Workflow, Action, pre-commit | [unpinned.yml]   | v0.4.0        | ✅             | ⚠️                | ✅           |

[unpinned.yml]: https://github.com/woodruffw/gha-hazmat/blob/main/.github/workflows/unpinned.yml

!!! note

    This audit has no effect on workflows that are covered by a workflow
    lockfile. See [GitHub Actions workflow lockfiles](./usage.md#workflow-lockfiles)
    for more information.

Detects "unpinned" Git repository references, including GitHub Actions
`#!yaml uses:` clauses and pre-commit `#!yaml rev:` clauses.

If a repository reference is pinned via branch or tag (i.e. a "symbolic
reference") instead of a SHA reference, GitHub Actions will use whatever
commit is at the tip of that branch or tag. GitHub does not have immutable
branches or tags, meaning that the action can change without the symbolic
reference changing.

This can be a security risk, as tag- or branch-pinned actions can be changed by
the upstream repository, either by force-pushing over the tag or updating the branch.

If the upstream repository is trusted, then symbolic references are
often suitable. However, if the upstream repository is not trusted, then
actions should be pinned by SHA reference.

By default, this audit applies a blanket hash-pinning policy:
all repositories must be pinned by SHA reference.

!!! note "Behavior change"

    Starting with zizmor v1.20.0, the default policy for `unpinned-uses`
    is to require hash-pinning on *all* actions, not just third-party ones.
    The previous behavior (of allowing `actions/*` and similar to be ref-pinned)
    is no longer the default but can be re-enabled via configuration;
    see the configuration section below for details.

This audit can be configured with a custom set of rules, e.g. to
allow symbolic references for trusted repositories or entire namespaces
(e.g. `foocorp/*`). See
[`unpinned-uses` - Configuration](#unpinned-uses-configuration) for details.

Specifying a configuration overrides the default policy above.

Other resources:

* [Palo Alto Networks Unit42: tj-actions/changed-files incident]

### Configuration { #unpinned-uses-configuration }

!!! note

    `unpinned-uses` is configurable in `v1.6.0` and later.

If the default `unpinned-uses` rules isn't suitable for your use case,
you can override it with a custom set of policies.

#### `rules.unpinned-uses.config.policies`

_Type_: `object`

The `rules.unpinned-uses.config.policies` object defines your `unpinned-uses`
policies.

Each member is a `#!yaml pattern: policy` rule, where `pattern` describes which
`#!yaml uses:` clauses to match and `policy` describes how to treat them.

The `pattern` is a repository pattern; see
[Configuration - Repository patterns](./configuration.md#repository-patterns)
for details.
~~~~~
