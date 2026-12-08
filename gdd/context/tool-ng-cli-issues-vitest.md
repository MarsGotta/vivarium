---
source: https://github.com/angular/angular-cli/issues/32182 and https://github.com/angular/angular-cli/issues/32343
date: 2026-12-08
---

# Angular CLI issues: no programmatic Vitest API, no --changed

Retrieved 2026-12-08 through the GitHub REST API (authenticated gh). Issue bodies are copied verbatim and truncated where marked; state and labels as returned.

## #32182 (open, created 2025-12-19, labels feature, feature: under consideration, area: @angular/build, angular/build:unit-test; 101 reactions)

(lines 1-200 of the source file)

~~~~~
Vitest integration lacks programmatic API for IDEs and advanced tooling
state: open; created: 2025-12-19T17:23:55Z; updated: 2026-01-08T13:18:18Z

### Command

test

### Description

Angular CLI’s current Vitest integration does not expose a supported programmatic integration surface for external tooling.

For advanced tooling such as mutation testing (StrykerJS) and IDE integrations, two capabilities are required, both of which are currently blocked:

1. The ability to override or extend the Vitest configuration at runtime.  
   This is needed to run Vitest in a mutation-testing mode, for example to change includes/excludes, disable threading, adjust environments, add setup files, or tweak dependency handling.

2. Access to the Vitest instance itself, so external tools can use Vitest APIs such as the `provide` API for mutant switching (injecting or replacing values during test execution).  
   Vitest `provide` API documentation: https://main.vitest.dev/api/advanced/vitest.html#provide

At the moment, Angular CLI fully encapsulates Vitest creation and configuration. As a result, external tools cannot integrate without re-implementing Angular CLI internals.

This issue is not limited to StrykerJS. Other tools in the ecosystem are running into the same limitation:

- The Vitest VS Code extension cannot detect or execute tests in Angular projects using the CLI Vitest setup:  
  https://github.com/vitest-dev/vscode/issues/686
- IDE and external tooling compatibility issues around Vitest are already being tracked by the Angular CLI team:  
  https://github.com/angular/angular-cli/issues/31734

We’d also like to thank the Angular team for the long-standing collaboration with the tooling ecosystem, and with StrykerJS in particular. Changes in Angular CLI over the years made it possible for tools like StrykerJS to support Angular with Karma reliably for a long time, and we really appreciate that effort. We hope we can work something out together again so the new Vitest-based architecture remains just as extensible and ecosystem-friendly.

### Describe the solution you'd like

We would like Angular CLI to expose a stable, supported API for its Vitest integration that external tools can build upon.

Concretely, this would include:

1. Runtime Vitest config overrides before instance creation  
   External tooling should be able to provide or merge Vitest configuration before the Vitest instance is created. This is required for use cases like mutation testing, where tools need to adjust runner-level behavior such as threading, test selection, setup files, or environment options.

2. Access to the actual Vitest instance  
   External tools need access to the real Vitest instance so they can:
   - Use the Vitest `provide` API for mutant switching and other runtime injections
   - Control test execution (for example related tests, name pattern filtering, or repeated runs)
   - Reset or manage internal state between runs in a supported way

3. An exported helper function, for example `buildAndCreateVitest(...)`

   This helper would:
   - Perform the Angular build
   - Load the compiled files into memory
 
[... truncated at 3000 characters]
--- comment by angular-robot[bot] 2026-01-05T13:18:39Z
<!-- 6374bc4f-3ca6-4ebb-b416-250033c91ab5 -->
This feature request is now candidate for our backlog! In the next phase, the community has 60 days to upvote. If the request receives more than 20 upvotes, we'll move it to our consideration list.

You can find more details about the feature request process in our [documentation](https://github.com/angular/angular/blob/e29eb8abfbfdfb793e08ac88e14b7ba6d2ff2136/docs/GITHUB_PROCESS.md#feature-request-process).

~~~~~

## #32343 (open, created 2026-01-21)

(lines 1-200 of the source file)

~~~~~
Allow passing --changed cli option to vitest
state: open; created: 2026-01-21T21:44:30Z

### Command

test

### Description

The `unit-test` builder does not provide a way to use the `--changed` vitest option: https://vitest.dev/guide/cli.html#changed. This will analyze the import graph and only run tests affected by a change, which is useful for running a subset of the test suite for pull requests. This option is not available through the vitest configuration file.

### Describe the solution you'd like

Add a `changed: <string>` option to the `unit-test` builder options which passes `--changed <string>` to the vitest runner.

### Describe alternatives you've considered

I don't think there are any good workarounds. Using `@analogjs/vitest-angular` exposes vitest directly, but requires more setup and is not an "official" package.

~~~~~
