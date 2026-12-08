---
source: "https://pnpm.io/settings#minimumreleaseage (raw: https://github.com/pnpm/pnpm.io/blob/main/docs/settings/dependency-resolution.md, last commit 2026-12-07)"
date: 2026-12-08
---

# pnpm minimumReleaseAge, exclusions and strict mode

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source at branch main (docs may run ahead of the 12.26.0 release). Excerpts below are verbatim; only the headings and the line references are added.

## minimumReleaseAge and minimumReleaseAgeExclude

(lines 457-508 of the source file)

~~~~~
### minimumReleaseAge

* Default: **1440**
* Type: **number (minutes)**

To reduce the risk of installing compromised or defective packages, you can delay the installation of newly published versions. In most cases, malicious releases are discovered and removed from the registry within an hour.

`minimumReleaseAge` defines the minimum number of minutes that must pass after a version is published before pnpm will install it. This applies to **all dependencies**, including transitive ones. For Node.js in `devEngines.runtime`, pnpm counts the window from the end of the UTC release date because the Node.js mirror publishes only the day. It does not apply to a [config dependency](../config-dependencies.md) pinned with `version+integrity`.

For example, the following setting ensures that only packages released at least one day ago can be installed:

```yaml title="pnpm-workspace.yaml"
minimumReleaseAge: 1440
```

A registry declared [`serverType: pnpr`](../registries.md#servertype) supports a `minimumReleaseAge` of at most 43200 minutes (30 days).

### minimumReleaseAgeExclude

* Default: **undefined**
* Type: **string[]**

If you set `minimumReleaseAge` but need certain dependencies to always install the newest version immediately, you can list them under `minimumReleaseAgeExclude`. The exclusion works by **package name** and applies to all versions of that package.

Example:

```yaml title="pnpm-workspace.yaml"
minimumReleaseAge: 1440
minimumReleaseAgeExclude:
- webpack
- react
```

In this case, all dependencies must be at least a day old, except `webpack` and `react`, which are installed immediately upon release.

You may also use patterns. For instance, allow all packages from your org:

```yaml title="pnpm-workspace.yaml"
minimumReleaseAge: 1440
minimumReleaseAgeExclude:
- '@myorg/*'
```

You may also exempt specific versions (or a list of specific versions using a disjunction with `||`). A versioned entry can use `*` or `?` after a literal scope, such as `@myorg/tool-*@1.2.3`. This exempts matching packages at that version, including packages added later. Exact versions ignore SemVer build metadata. For example, an exception for `1.0.0-rc.1+build.7` matches `1.0.0-rc.1`.

```yaml title="pnpm-workspace.yaml"
minimumReleaseAge: 1440
minimumReleaseAgeExclude:
- nx@21.6.5
- webpack@4.47.0 || 5.102.1
```

~~~~~

## minimumReleaseAgeStrict

(lines 550-562 of the source file)

~~~~~
### minimumReleaseAgeStrict

* Default: **true** if [`minimumReleaseAge`](#minimumreleaseage) is explicitly configured, **false** otherwise
* Type: **Boolean**

Controls how pnpm behaves when no version of a dependency satisfies the [`minimumReleaseAge`](#minimumreleaseage) constraint within the requested range. When `false`, pnpm falls back to a version that doesn't meet the `minimumReleaseAge` constraint so installation can still succeed. When `true`, pnpm fails resolution instead.

The default depends on whether you configured `minimumReleaseAge` yourself: if you set it explicitly (in `pnpm-workspace.yaml`, in the global `config.yaml`, through a `PNPM_CONFIG_*` variable, or on the command line), strict mode is on by default so the setting is enforced. The built-in default of `minimumReleaseAge` (1440 minutes) is non-strict for backward compatibility.

```yaml title="pnpm-workspace.yaml"
minimumReleaseAgeStrict: true
```

~~~~~
