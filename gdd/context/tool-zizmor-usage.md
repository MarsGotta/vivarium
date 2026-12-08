---
source: https://github.com/zizmorcore/zizmor/blob/main/docs/usage.md
date: 2026-12-08
---

# zizmor usage: exit codes and workflow lockfiles

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Exit codes

(lines 590-614 of the source file)

~~~~~
## Exit codes

`zizmor` will exit with a variety of exit codes, depending on how
you invoke it and what happens during the run. In general:

| Code | Meaning |
| ---- | ------- |
| 0    | Successful audit; no findings to report (or SARIF mode enabled). |
| 1    | Error during audit; consult output. |
| 2    | Argument parsing failure; consult output. |
| 3    | No inputs were collected. |
| 11   | One or more findings found; highest finding is "informational" level. |
| 12   | One or more findings found; highest finding is "low" level. |
| 13   | One or more findings found; highest finding is "medium" level. |
| 14   | One or more findings found; highest finding is "high" level. |

All other exit codes are currently reserved.

!!! note

    Exit code `3` is available in `v1.21.0` and later. Versions before this
    do not assign any special meaning to exit code `3`.

!!! warning "Removal"
~~~~~

## Online and offline mode

(lines 178-183 of the source file)

~~~~~
- If `ZIZMOR_OFFLINE` is set, then `zizmor` runs in offline mode.
- If `GH_TOKEN`, `GITHUB_TOKEN` or `ZIZMOR_GITHUB_TOKEN` is set, then `zizmor` runs in online mode with audits.
    - Additionally `ZIZMOR_NO_ONLINE_AUDITS` is set, then `zizmor` runs
      online sans audits.
- If neither `ZIZMOR_OFFLINE` nor `GH_TOKEN`/`GITHUB_TOKEN`/`ZIZMOR_GITHUB_TOKEN` are set, then `zizmor` runs
  in offline mode.
~~~~~

## GitHub Actions workflow lockfiles

(lines 1151-1210 of the source file)

~~~~~
### GitHub Actions workflow lockfiles { #workflow-lockfiles }

!!! tip

    Support for workflow lockfiles is available in `v1.32.0` and later.

!!! warning "Experimental"

    `zizmor`'s support for workflow lockfiles is currently **experimental**.
    You will probably encounter bugs if you run `zizmor` on a repository
    that uses a lockfile; please
    [report any issues you have](https://github.com/zizmorcore/zizmor/issues/new)!

As of October 2026, GitHub Actions [supports lockfiles for workflows].

zizmor makes a best-effort attempt to remain compatible with whatever the current
state is, but will not retain backwards compatibility
beyond what GitHub decides to support.

If you decide to experiment with workflow lockfiles (and `zizmor`'s support
for them), we **strongly encourage** you to read GitHub's [workflow dependency lockfiles]
documentation and be aware of some current limitations:

- Workflow lockfiles cannot currently lock reusable workflow calls.

    If you have reusable workflow calls, you currently need to hash-pin them
    manually. `zizmor`'s [unpinned-uses] audit will flag this.

    !!! tip

        See github/gh-actions-lock#179 for more information.

- Workflow lockfiles cannot currently lock composite actions themselves (i.e.
  `action.yml` definitions). Composite actions are locked indirectly when _used_
  by a workflow, but not on their own yet.

    If you have composite action definitions, you currently need to hash-pin them
    manually. `zizmor`'s [unpinned-uses] audit will flag this.

    !!! tip

        See github/gh-actions-lock#183 for more information.

- Workflow lockfiles cannot currently lock some other forms of action mutability,
  including Docker images.

    If you have Docker image references, you currently need to hash-pin them
    manually. `zizmor`'s [unpinned-images] audit will flag this.

    !!! tip

        See github/gh-actions-lock#128 for more information.

[supports lockfiles for workflows]: https://github.blog/changelog/2026-10-28-github-actions-workflow-lockfiles-are-generally-available/

[workflow dependency lockfiles]: https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles

[unpinned-uses]: ./audits.md#unpinned-uses

[unpinned-images]: ./audits.md#unpinned-images
~~~~~
