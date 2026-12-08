---
source: https://github.com/stryker-mutator/stryker-js/issues/5655, /issues/5811, /issues/5729
date: 2026-12-08
---

# StrykerJS issues: Angular CLI Vitest builder not supported

Retrieved 2026-12-08 through the GitHub REST API (authenticated gh). Bodies and comments are copied verbatim and truncated where marked.

## #5655 Angular 21 support using vitest (open, created 2025-11-28)

(lines 1-200 of the source file)

~~~~~
Angular 21 support using vitest
state: open; created: 2025-11-28T19:08:34Z

I have updated my angular app from v20 to v21 and I was using vitest using analog/angular and nx/vite. Now, as Angular 21 supports by default vitest, I have remove analog and nx vite dependencies and I have updated angular.json file to use the correct config to use vitest config "provided" by angular.

Now, mutation test does not work. I think the issues is because is not supported yet (which is normal because last Angular 21 was released few days ago).

Using vitest with analog was working fine. I think there is an issue with the config provided by angular core (I don't know exactly).
Maybe I'm missing some config.
--- comment by nicojs 2025-12-30T08:48:09Z
Progress update: @Andreas02-dev investigated this issue and opened https://github.com/angular/angular-cli/issues/32182. Please upvote that issue, so it gets prioritized accordingly.
[... truncated at 700 characters]
--- comment by nicojs 2025-12-30T20:31:07Z
I found a temporary workaround. It works using the undocumented `ng test --dump-virtual-files`. Here is the gist:

1. Put `"buildCommand: "ng test --dump-virtual-files --watch=false"` in stryker config. That way, stryker will run angular to generate the test build output files.
2. Next, you need to recreate the vitest config that Angular generates. This is what I already did, so my config might work. 

You can see the working example here: https://github.com/nicojs/angular-vitest-stryker-workaround

<details>
<summary>Vitest config</summary>

```ts
import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    coverage: {
      excludeAfterRemap: true,
      repor
[... truncated at 700 characters]

~~~~~

## #5811 No tests were found (open, created 2026-02-13), maintainer reply

(lines 1-200 of the source file)

~~~~~
No tests were found
state: open; created: 2026-02-13T18:51:59Z

**Summary**

I have been trying to use stryker with angular for several years now. I'm trying again, now and then, without success.

My current problem is the following

```shell
 npx stryker run
19:20:52 (2804) WARN ProjectReader Glob pattern "!src/test.ts" did not exclude any files.
19:20:52 (2804) WARN ProjectReader Glob pattern "!src/environments/*.ts" did not exclude any files.
19:20:52 (2804) INFO ProjectReader Found 4 of 204 file(s) to be mutated.
19:20:52 (2804) INFO Instrumenter Instrumented 4 source file(s) with 7 mutant(s)
19:20:53 (2804) INFO ConcurrencyTokenProvider Creating 19 test runner process(es).
19:20:55 (2804) INFO DryRunExecutor Starting initial test run (vitest test runner with "perTest" coverage analysis). This may take a while.
19:20:56 (23568) WARN VitestTestRunner Vitest failed to find test files related to mutated files. Either disable `vitest.related` or import your source files directly from your test files. See https://stryker-mutator.io/docs/stryker-js/troubleshooting/#vitest-failed-to-find-test-files-related-to-mutated-files
19:20:56 (2804) INFO DryRunExecutor No tests were found
19:20:56 (2804) ERROR Stryker No tests were executed. Stryker will exit prematurely. Please check your configuration.

```

I'm now on fresh angular 21 with everything to
[... truncated at 1300 characters]
--- comment by jaspervdveen 2026-02-14T13:33:35Z
Hi @hadrien-thomas-dev, Stryker can’t properly support Angular 21 right now because the Angular CLI fully encapsulates Vitest creation and configuration, and Stryker needs access to that.

There is a temporary workaround to get Stryker running on your project. Please see: https://github.com/stryker-mutator/stryker-js/issues/5655

Also, please consider upvoting the Angular CLI issue we created to address this. We would like the Angular team to make changes on their side so tools like Stryker can properly plug into the Vitest setup: https://github.com/angular/angular-cli/issues/32182

~~~~~

## #5729 vitest-runner with Angular contentChild signal (closed 2026-01-15): reporter config using the Analog plugin

(lines 1-200 of the source file)

~~~~~
Error when using vitest-runner with Angular contentChild signal
state: closed; created: 2026-01-15T15:12:22Z; closed: 2026-01-30T17:05:45Z

**Summary**

I'm experiencing an issue when I run Stryker with the vitest-runner when the mutator tries to modify a `contentChild` signal. This doesn't seem to be an issue with the `@ContentChild` decorator.

By telling stryker to avoid mutating the line below I can see that the run passes:

```ts
  // Stryker disable all
  readonly detail = contentChild(StepDetailDirective, { read: TemplateRef });
  // Stryker restore all
```

**Stryker config**

Below the "targetPath" is dynamic depending on the library under test (using NX).

```json
{    // Common settings
    packageManager: 'npm',
    reporters: ['progress', 'json'],
    testRunner: 'vitest',
    timeoutMS: 60000,
    coverageAnalysis: 'perTest',
    cleanTempDir: 'always',
    concurrency: 4,
    disableTypeChecks: false,
    ignoreStatic: true,
    ignorers: ['angular'],
    checkers: ['typescript'],
    
    // Incremental mode (speeds up subsequent runs)
    incremental: true,
    incrementalFile: `stryker-reports/${targetPath}-incremental.json`,

    // Dynamic settings based on the library path
    jsonReporter: {
      fileName: `stryker-reports/${targetPath}-mutations.json`,
    },
    vitest: {
      configFile: `${targetPath}/vite.config.mts`,
      related: false
    },
    tsconfigFile: `${targetPath}/tsconfig.stryker.json`,
    mutate: [
       ${targetPath}/**/*.ts`,
      `!${targetPath}/**/*.spec.ts`,
      `!${targetPath}/**/*.stories.ts`,
      `!${targetPath}/**/*.module.ts`,
      `!${targetPath}/**/index.ts`,
      `!${targetPath}/**/test-setup.ts`,
      `!${targetPath}/e2e-tests/**/*.ts`,
      `!${targetPath}/docs/**/*.ts`,
      `!${targetPath}/.storybook/**/*.ts`,
    ]
}
```

**Test runner config**

Vitest Config (vite.config.mts)

```json
{
  root: __dirname,
  cacheDir: '../../../../node_modules/.vite/libs/.../ui',
  plugins: [angular(), nxViteTsPaths(), nxCopyAssetsPlugin(['*.md'])],
  ssr: {
    noExternal: ['...'],
  },
  test: {
    name: getNxProjectName(),
    watch: false,
    globals: true,
    environment: 'jsdom',
    include: ['src/**/*.spec.ts'],
    setupFiles: ['src/test-setup.ts'],
    reporters: ['default'],
    coverage: {
      reporter: ['lcov'],
      reportsDirectory: `${getNxWorkspaceRoot()}/coverage/${getNxProjectName()}`,
      provider: 'v8' as const,
      include: ['src/**/*.ts'],
    },
  },
}
```

**Stryker environment**

<!-- Please list your stryker plugins + versions here (output of `npm ls | grep stryker` or `npm ls | findstr "stryker"` on Windows) -->

```
    "@stryker-mutator/core": "^9.4.0",
    "@stryker-mutator/typescript-checker":
[... truncated at 2600 characters]

~~~~~
