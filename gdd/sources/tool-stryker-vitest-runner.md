---
source: https://github.com/stryker-mutator/stryker-js/blob/master/docs/vitest-runner.md
date: 2026-12-08
---

# StrykerJS Vitest runner (options and limitations)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Install and bring your own vitest

(lines 1-20 of the source file)

~~~~~
---
title: Vitest Runner
custom_edit_url: https://github.com/stryker-mutator/stryker-js/edit/master/docs/vitest-runner.md
---

_Since v7.0_

A plugin to use the [vitest](https://vitest.dev/) test runner in Stryker.

## Install

Install `@stryker-mutator/vitest-runner` locally within your project folder, like so:

```bash
npm i --save-dev @stryker-mutator/vitest-runner
```

## Bring your own test runner

This plugin does not come packaged with it's own version of `vitest`, instead install your own version of `vitest` in your project. See [`@stryker-mutator/vitest-runner`'s package.json file](https://github.com/stryker-mutator/stryker-js/blob/master/packages/vitest-runner/package.json#L52) to discover the minimal required version of `vitest`.
~~~~~

## Options

(lines 37-66 of the source file)

~~~~~
### `vitest.configFile` [`string` | `undefined`]

Default: `undefined`

Specify a ['vitest.config.js' file](https://vitest.dev/config/) to be loaded. By default vitest will look for a `vitest.config.js` (or `.ts`) file in the root of your project.

### `vitest.dir` [`string` | `undefined`]

_Since v7.1_

Default: `undefined`

Configure the `--dir <path>` command line option. See https://vitest.dev/guide/cli.html#options.

### `vitest.related` [`boolean`]

Default: `true`

If set to `true`, Vitest will only run tests that are related to the mutated files. It uses the [`related`](https://vitest.dev/guide/cli.html#vitest-related) under the hood. Disable this if your test files don't import your source files directly, for example when using API calls to call your server code in integration tests.

### vitest.pool [`threads` | `forks` | `vmThreads` | `vmForks`]

_Since v10.1.0_

Default: `threads`

Pool used to run tests in. Look at the [Vitest documentation](https://vitest.dev/config/pool) for more information.

NOTE: The `vmForks` pool is not supported by Vitest versions below 1.0.0 since this was introduced in Vitest v1.
~~~~~

## Limitations

(lines 115-122 of the source file)

~~~~~
## Limitations

The vitest runner has the following limitations:

- Currently, only `threads: true` is supported. If you need it if off, please let us know by opening a [feature request](https://github.com/stryker-mutator/stryker-js/issues/new?assignees=&labels=%F0%9F%9A%80+Feature+request&projects=&template=feature_request.md&title=[vitest]+allow+disabled+threads+mode).
- Currently, [Browser Mode](https://vitest.dev/guide/browser.html) is not supported. If you're using browser mode and want support for it in StrykerJS, please open a [feature request](https://github.com/stryker-mutator/stryker-js/issues/new?assignees=&labels=%F0%9F%9A%80+Feature+request&projects=&template=feature_request.md&title=[vitest]+support+browser+mode)
- Your `coverageAnalysis` property is ignored. The vitest runner plugin will always use `"perTest"` coverage analysis (which yields the best performance anyway).
~~~~~
