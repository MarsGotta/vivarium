---
source: https://github.com/typescript-eslint/typescript-eslint/blob/main/docs/users/Dependency_Versions.mdx
date: 2026-12-08
---

# typescript-eslint: supported TypeScript versions policy

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

The page renders the supported range from the package's peerDependencies. On 2026-12-08 the registry shows `typescript-eslint@8.75.0` with peer `typescript: ">=4.8.4 <6.1.0"` and an optional peer `@typescript/native: "npm:typescript@>=7.1.0-dev.20261009.1 || >=7.1.0-beta <7.1.0-dev"` (see tool-registry-npm.md).

## Dependency versions page (MDX source)

(lines 32-68 of the source file)

~~~~~
## TypeScript

<blockquote>
  <p>
    The version range of TypeScript currently supported is{' '}
    <code>{eslintPluginPackageJson.peerDependencies.typescript}</code>.
  </p>
</blockquote>

We mirror [DefinitelyTyped's version support window](https://github.com/DefinitelyTyped/DefinitelyTyped/#support-window) - meaning we only support versions of TypeScript less than 2 years old.

You may find that our tooling works on older TypeScript versions however we provide no guarantees and **_we will not accept issues against unsupported versions_**.

We will always endeavor to support the latest stable version of TypeScript.
Sometimes, but not always, changes in TypeScript will not require breaking changes in this project, and so we are able to support more than one version of TypeScript.
In some cases, we may even be able to support additional pre-releases (i.e. betas and release candidates) of TypeScript, but only if doing so does not require us to compromise on support for the latest stable version.

### Supporting New TypeScript Releases

With each new TypeScript release we file an issue to track the changes in the new version. The issue should always be pinned, and you can also [find the issues by searching for issues tagged with "New TypeScript Version"](https://github.com/typescript-eslint/typescript-eslint/issues?q=is%3Aissue+label%3A%22New+TypeScript+Version%22+sort%3Acreated-desc). If the issue is open, we do not have official support yet - please be patient.

In terms of what versions we support:

- We do not support the `beta` releases.
- We _generally_ do not officially support the `rc` releases.
- We endeavor to support the latest stable TypeScript versions as soon as possible after the release.

Generally we will begin working on supporting the next release when the `rc` version is released.

### Version Warning Logs

Note that our packages have an open `peerDependency` requirement in order to allow for experimentation on newer/beta versions of TypeScript.

If you use a non-supported version of TypeScript, the parser will log a warning to the console.
If you want to disable this warning - or instead make the parser throw, so that unsupported versions fail your lint run (e.g., in CI) - you can configure this in your `parserOptions`.
See: [Packages > Parser > `onUnsupportedTypeScriptVersion`](../packages/Parser.mdx#onunsupportedtypescriptversion).
~~~~~
