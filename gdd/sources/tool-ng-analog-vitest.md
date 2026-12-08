---
source: https://github.com/analogjs/analog/blob/main/packages/vitest-angular/README.md, /packages/vite-plugin-angular/README.md, /apps/docs-analog/src/content/features/testing/overview.md (last commit 2026-11-28)
date: 2026-12-08
---

# Analog: running Vitest directly on Angular code

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source at branch main. Excerpts below are verbatim; only the headings and the line references are added. Analog is a community project; its comparison table is its own claim.

## vitest-angular: description

(lines 1-3 of the source file)

~~~~~
# @analogjs/vitest-angular

A standalone builder for running tests with Vitest and Angular.
~~~~~

## vitest-angular: manual setup (Node)

(lines 71-96 of the source file)

~~~~~
### Setup for Running Tests in Node

To setup Vitest, create a `vite.config.mts` at the root of your project:

```ts
/// <reference types="vitest" />
import { defineConfig } from 'vite';

import angular from '@analogjs/vite-plugin-angular';

export default defineConfig(({ mode }) => ({
  plugins: [angular()],
  test: {
    globals: true,
    setupFiles: ['src/test-setup.ts'],
    environment: 'jsdom',
    include: ['src/**/*.{test,spec}.{js,mjs,cjs,ts,mts,cts,jsx,tsx}'],
    reporters: ['default'],
  },
}));
```

Next, define a `src/test-setup.ts` file to setup the `TestBed`:

### Zoneless setup

~~~~~

## vitest-angular: zoneless setup

(lines 95-108 of the source file)

~~~~~
### Zoneless setup

As of Angular v21, `Zoneless` change detection is the default for new projects.

Use the following setup:

```ts
// src/test-setup.ts
import '@angular/compiler';
import '@analogjs/vitest-angular/setup-snapshots';
import '@analogjs/vitest-angular/setup-serializers';

import { setupTestBed } from '@analogjs/vitest-angular/setup-testbed';

~~~~~

## vitest-angular: running tests

(lines 189-205 of the source file)

~~~~~
## Running Tests

To run unit tests, use the `test` command:

```shell
npm run test
```

```shell
yarn test
```

```shell
pnpm test
```

> The `npx vitest` command can also be used directly.
~~~~~

## vite-plugin-angular: options (jit, disableTypeChecking, tsconfig)

(lines 53-68 of the source file)

~~~~~
## Plugin Options

All options are optional.

| Option                  | Default                                   | Description                                                                                                                                                                                               |
| ----------------------- | ----------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `tsconfig`              | `tsconfig.app.json`                       | Path to the tsconfig used for compilation, or a function returning it. Libraries default to `tsconfig.lib.json` and tests to `tsconfig.spec.json`.                                                        |
| `workspaceRoot`         | `NX_WORKSPACE_ROOT`, then `process.cwd()` | Absolute path to the workspace root. Set it in monorepos where the app is not the working directory.                                                                                                      |
| `inlineStylesExtension` | `'css'`                                   | Stylesheet language for inline component `styles`, such as `'scss'`. See [CSS Pre-processors](https://analogjs.org/docs/packages/vite-plugin-angular/css-preprocessors).                                  |
| `jit`                   | `true` in tests, `false` otherwise        | Compile components in JIT mode instead of AOT.                                                                                                                                                            |
| `include`               | `[]`                                      | Additional globs, relative to the workspace root, to add to compilation, such as components from a library outside the tsconfig `include`.                                                                |
| `liveReload`            | `true`                                    | Enables Angular component HMR during development. This is separate from Vite's `server.hmr` transport option.                                                                                             |
| `disableTypeChecking`   | `true`                                    | Skips semantic and template diagnostics during compilation. Set to `false` to report type errors from the Vite build.                                                                                     |
| `fileReplacements`      | `[]`                                      | Replaces source files at build time, like `fileReplacements` in `angular.json`. Use `{ replace, with }`, or `{ replace, ssr }` for the SSR build. `with` and `ssr` paths resolve against `workspaceRoot`. |
| `fastCompile`           | `false`                                   | Opts into the [fast compile path](#fast-compile-mode).                                                                                                                                                    |
| `fastCompileMode`       | `'full'`                                  | Output mode for `fastCompile`: `'full'` for apps, `'partial'` for publishing libraries.                                                                                                                   |
~~~~~

## vite-plugin-angular: type checking with ngc

(lines 103-111 of the source file)

~~~~~
When `fastCompile` is enabled, template and input type errors will not surface during compilation. Run `ngc -p tsconfig.app.json --noEmit` as a separate step in your build script to keep full type safety:

```json
{
  "scripts": {
    "build": "ngc -p tsconfig.app.json --noEmit && vite build"
  }
}
```
~~~~~

## Analog docs: Angular support for Vitest (comparison table)

(lines 20-45 of the source file)

~~~~~
## Angular support for Vitest

In Angular v21, stable support for Vitest directly through the Angular CLI was introduced for new Angular projects. While both Analog and Angular support running tests with Vitest, there are some similarities and key differences.

The table below shows the features available across both choices.

| Vitest               | Analog    | Angular      |
| -------------------- | --------- | ------------ |
| Angular Versions     | v20+      | v21+         |
| Support              | Community | Angular Team |
| Builders             | ✅        | ✅           |
| Schematics           | ✅        | ✅           |
| Migrations           | ✅        | ✅           |
| Browser Mode         | ✅        | ✅           |
| Fully Configurable   | ✅        | ⚠️           |
| Vitest CLI           | ✅        | ❌           |
| Vitest Workpsaces    | ✅        | ❌           |
| Custom Environments  | ✅        | ❌           |
| Custom Providers     | ✅        | ❌           |
| IDE extensions       | ✅        | ❌           |
| Buildable Libs       | ✅        | ❌           |
| Module Mocking/Graph | ✅        | ❌           |
| Types                | ✅        | ❌           |

The table above is not to compare the two solutions, but to provide the information on what features are supported by each implementation. Choose the solution that best fits your needs and priorities.

~~~~~
