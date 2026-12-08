---
source: https://github.com/angular/angular-cli/blob/v22.3.0/packages/angular/build/src/builders/unit-test/schema.json
date: 2026-12-08
---

# Angular CLI 22.3.0: @angular/build:unit-test options

Retrieved 2026-12-08 by raw file download (curl) at tag v22.3.0. The property list below was printed by a script (name | type | enum | default | first 400 characters of the description); text is verbatim. The same file on branch main additionally has a `runnerArgs` property (added by commit 6dfd8838c4 on 2026-11-16), which is not in v22.3.0.

## Options (v22.3.0)

(lines 1-33 of the source file)

~~~~~
buildTarget | string |  |  | Specifies the build target to use for the unit test build in the format `project:target[:configuration]`. This defaults to the `build` target of the current project with the `development` configuration. You can also pass a comma-separated list of configurations. Example: `project:target:production,staging`.
tsConfig | string |  |  | The path to the TypeScript configuration file, relative to the workspace root. Defaults to `tsconfig.spec.json` in the project root if it exists. If not specified and the default does not exist, the `tsConfig` from the specified `buildTarget` will be used.
runner | string | ["karma", "vitest"] | vitest | Specifies the test runner to use for test execution.
runnerConfig | ['string', 'boolean'] |  | False | Specifies the configuration file for the selected test runner. If a string is provided, it will be used as the path to the configuration file. If `true`, the builder will search for a default configuration file (e.g., `vitest-base.config.mts` or `karma.conf.js`). If `false`, no external configuration file will be used.\nFor Vitest, this enables advanced options and the use of custom plugins. Pleas
browsers | array |  |  | Specifies the browsers to use for test execution. When not specified, the Vitest runner runs tests in a Node.js environment using `happy-dom` if it is installed, otherwise `jsdom`, and the Karma runner uses the browsers of its configuration. Browser names ending with `Headless` enable headless mode (e.g., `ChromiumHeadless` for Vitest with the Playwright provider, or `ChromeHeadless` for Karma).
browserViewport | string |  |  | Specifies the browser viewport dimensions for browser-based tests in the format `widthxheight`.
include | array |  | ['**/*.spec.ts', '**/*.test.ts'] | Specifies glob patterns of files to include for testing, relative to the project source root. This option also has special handling for directory paths (includes all test files within) and file paths (includes the corresponding test file if one exists).
exclude | array |  |  | Specifies glob patterns of files to exclude from testing, relative to the project source root.
filter | string |  |  | Specifies a regular expression pattern to match against test suite and test names. Only tests with a name matching the pattern will be executed. For example, `^App` will run only tests in suites beginning with 'App'.
watch | boolean |  |  | Enables watch mode, which re-runs tests when source files change. Defaults to `true` in TTY environments and `false` otherwise.
headless | boolean |  |  | Forces all configured browsers to run in headless mode. When using the Vitest runner, this option is ignored if no browsers are configured. The Karma runner does not support this option.
debug | boolean |  | False | Enables debugging mode for tests, allowing the use of the Node Inspector.
ui | boolean |  |  | Enables the Vitest UI for interactive test execution. This option is only available for the Vitest runner.
isolate | boolean |  |  | Enables isolation for test execution. When true, Vitest runs tests in separate threads or processes. This option is only available for the Vitest runner. Defaults to false to align with the Karma/Jasmine experience.
splitting | boolean |  | True | Enables code splitting for test execution. When enabled, shared code between test files is split into separate chunks. Issues with live ESM bindings in Node.js environments (such as uninitialized exports or mocking failures) can be resolved by disabling splitting. This option is only available for the Vitest runner.
quiet | boolean |  |  | Suppresses the verbose build summary and stats table on each rebuild. Defaults to `true` locally and `false` in CI environments.
coverage | boolean |  |  | Enables coverage reporting for tests. If not specified, the coverage configuration from a runner configuration file will be used if present. Otherwise, coverage is disabled by default.
coverageInclude | array |  |  | Specifies glob patterns of files to include in the coverage report.
coverageExclude | array |  |  | Specifies glob patterns of files to exclude from the coverage report.
coverageReporters | array |  |  | Specifies the reporters to use for coverage results. Each reporter can be a string representing its name, or a tuple containing the name and an options object. Built-in reporters include 'html', 'lcov', 'lcovonly', 'text', 'text-summary', 'cobertura', 'json', and 'json-summary'.
coverageThresholds | object |  |  | Specifies minimum coverage thresholds that must be met. If thresholds are not met, the builder will exit with an error.
coverageWatermarks | object |  |  | Specifies coverage watermarks for the HTML reporter. These determine the color coding for high, medium, and low coverage.
reporters | array |  |  | Specifies the reporters to use during test execution. Each reporter can be a string representing its name, or a tuple containing the name and an options object. Built-in reporters include 'default', 'verbose', 'dots', 'json', 'junit', 'tap', 'tap-flat', and 'html'. You can also provide a path to a custom reporter.
outputFile | string |  |  | Specifies a file path for the test report. This path is used by every configured reporter that writes to a file. To write a separate file for each reporter, use the tuple format `['reporter-name', { outputFile: '...' }]` within the `reporters` option. When not provided, output is written to the console.
providersFile | string |  |  | Specifies the path to a TypeScript file that provides an array of Angular providers for the test environment. The file must contain a default export of the provider array.
polyfills | array |  |  | A list of polyfills to include in the build. Can be a full path for a file, relative to the current workspace or module specifier. Example: 'zone.js'. If not specified, polyfills will be inherited from the build target.
setupFiles | array |  |  | A list of paths to global setup files that are executed before the test files. The application's polyfills and the Angular TestBed are always initialized before these files.
progress | boolean |  |  | Shows build progress information in the console. Defaults to the `progress` setting of the specified `buildTarget`.
listTests | boolean |  | False | Lists all discovered test files and exits the process without building or executing the tests.
dumpVirtualFiles | boolean |  | False | Dumps build output files to the `.angular/cache` directory for debugging purposes.

~~~~~
