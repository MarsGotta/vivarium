---
source: https://github.com/angular/angular-cli/tree/v22.3.0/packages/angular/build/src/builders/unit-test/runners/vitest (and runner-args.ts on branch main)
date: 2026-12-08
---

# Angular CLI unit-test builder: how it creates Vitest

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source (browser-provider.ts and plugins.ts at tag v22.3.0; runner-args.ts at branch main, commit 6dfd8838c4, 2026-11-16, not yet in a release tag checked here). Excerpts below are verbatim; only the headings and the line references are added.

## browser-provider.ts: provider discovery

(lines 23-41 of the source file)

~~~~~
function findBrowserProvider(
  projectResolver: (packageName: string) => string,
): BrowserBuiltinProvider | undefined {
  const requiresPreview = !!process.versions.webcontainer;

  // One of these must be installed in the project to use browser testing
  const vitestBuiltinProviders = requiresPreview
    ? (['preview'] as const)
    : (['playwright', 'webdriverio', 'preview'] as const);

  for (const providerName of vitestBuiltinProviders) {
    try {
      projectResolver(`@vitest/browser-${providerName}`);

      return providerName;
    } catch {}
  }

  return undefined;
~~~~~

## browser-provider.ts: browser name normalization

(lines 50-61 of the source file)

~~~~~
export function normalizeBrowserName(browserName: string): BrowserInstanceConfiguration {
  // Normalize browser names to match Vitest's expectations for headless but also supports karma's names
  // e.g., 'ChromeHeadless' -> 'chrome', 'FirefoxHeadless' -> 'firefox'
  // and 'Chrome' -> 'chrome', 'Firefox' -> 'firefox'.
  const normalized = browserName.toLowerCase();
  const headless = normalized.endsWith('headless');

  return {
    browser: headless ? normalized.slice(0, -8) : normalized,
    headless: headless,
  };
}
~~~~~

## plugins.ts: user Vitest config overrides

(lines 189-233 of the source file)

~~~~~
      if (reporters !== undefined) {
        delete testConfig?.reporters;
      }

      if (
        options.coverage.reporters !== undefined &&
        testConfig?.coverage &&
        'reporter' in testConfig.coverage
      ) {
        delete testConfig.coverage.reporter;
      }

      if (testConfig?.projects?.length) {
        this.warn(
          'The "test.projects" option in the Vitest configuration file is not supported. ' +
            'The Angular CLI Test system will construct its own project configuration.',
        );
        delete testConfig.projects;
      }

      if (testConfig?.include) {
        this.warn(
          'The "test.include" option in the Vitest configuration file is not supported. ' +
            'The Angular CLI Test system will manage test file discovery.',
        );
        delete testConfig.include;
      }

      if (testConfig?.watch !== undefined && testConfig.watch !== options.watch) {
        this.warn(
          `The "test.watch" option in the Vitest configuration file is overridden by the builder's ` +
            `watch option. Please use the Angular CLI "--watch" option to enable or disable watch mode.`,
        );
        delete testConfig.watch;
      }

      if (testConfig?.exclude) {
        this.warn(
          'The "test.exclude" option in the Vitest configuration file is evaluated after ' +
            'tests are compiled. For better build performance, please use the Angular CLI ' +
            '"exclude" option instead.',
        );
      }

      // Merge user-defined plugins from the Vitest config with the CLI's internal plugins.
~~~~~

## plugins.ts: V8 coverage limited to Chromium

(lines 610-621 of the source file)

~~~~~
  const unsupportedBrowsers = browsersToCheck
    .map((b) => normalizeBrowserName(b).browser)
    .filter((b) => !['chrome', 'chromium', 'edge'].includes(b));

  if (unsupportedBrowsers.length > 0) {
    throw new Error(
      `Code coverage is enabled, but the following configured browsers do not support the V8 coverage provider: ` +
        `${unsupportedBrowsers.join(', ')}. ` +
        `V8 coverage is only supported on Chromium-based browsers (e.g., Chrome, Chromium, Edge). ` +
        `Please use the "istanbul" coverage provider (requires "@vitest/coverage-istanbul"), ` +
        `remove the unsupported browsers, or disable coverage.`,
    );
~~~~~

## runner-args.ts (main): options deliberately not supported

(lines 123-138 of the source file)

~~~~~
const UNSUPPORTED_OPTIONS: ReadonlyMap<string, string> = new Map([
  ['browser', 'Use the "browsers" and "headless" options instead.'],
  [
    'changed',
    'Tests are executed from bundled output which prevents Vitest from determining the affected tests.',
  ],
  ['config', 'Use the "runnerConfig" option instead.'],
  ['coverage', 'Use the "coverage" options instead.'],
  [
    'dir',
    'Test discovery is managed by the builder. Use the "include" and "exclude" options instead.',
  ],
  ['exclude', 'Use the "exclude" option instead.'],
  ['globals', 'The option is managed by the builder.'],
  ['inspect', 'Use the "debug" option instead.'],
  ['inspectBrk', 'Use the "debug" option instead.'],
~~~~~
