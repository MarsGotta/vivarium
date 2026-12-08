---
source: https://github.com/stryker-mutator/stryker-js/blob/master/docs/configuration.md
date: 2026-12-08
---

# StrykerJS configuration: incremental, mutate ranges, testFiles, testRunner, thresholds

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## incremental / incrementalFile

(lines 356-373 of the source file)

~~~~~
### `incremental` [`boolean`]

Default: `false`<br />
Command line: `--incremental`<br />
Config file: `"incremental": true`<br />

Enable 'incremental mode'. Stryker will store results in a file and use that file to speed up the next `--incremental` run.
See [incremental](./incremental.md) for more details.

### `incrementalFile` [`string`]

Default: `"reports/stryker-incremental.json"`<br />
Command line: `--incrementalFile reports/stryker-incremental-alternative.json`<br />
Config file: `"incrementalFile": "reports/stryker-incremental-alternative.json"`<br />

Specify the file to use for incremental mode.
See [incremental](./incremental.md) for more details.
~~~~~

## mutate (with mutation ranges)

(lines 420-448 of the source file)

~~~~~
### `mutate` [`string[]`]

Default: `['{src,lib}/**/!(*.+(s|S)pec|*.+(t|T)est).+(cjs|mjs|js|ts|mts|cts|jsx|tsx|html|vue|svelte)', '!{src,lib}/**/__tests__/**/*.+(cjs|mjs|js|ts|mts|cts|jsx|tsx|html|vue|svelte)']`<br />

- Config file: `"mutate": ["src/**/*.js", "a.js"]` or `"mutate": ["src/**/*.ts","!src/**/*.spec.ts","!src/**/*.module.ts"]`
- Command line:
  - `--mutate "src/**/*.js", "a.js"`, `-m "src/**/*.js", "a.js"`
  - `--mutate "src/**/*.ts","!src/**/*.spec.ts","!src/**/*.module.ts"` (For usage of `*`, `**` and other [globbing expressions see above](#usage-of-globbing-expressions-on-options))
  - `--mutate src/app/home/home.component.ts`, for one specific file
  - `--mutate "src/app/home/*.ts","!src/app/home/*.spec.ts"`, if you want to mutate just one specific directory

With `mutate` you configure the subset of files or just one specific file to be mutated. These should be your _production code files_, and definitely not your test files.
(Whereas with [`ignorePatterns`](#ignorepatterns-string) you prevent non-relevant files from being copied to the [sandbox directory](#tempdirname-string) in the first place)

The default will try to guess your production code files based on sane defaults. It reads like this:

- Include all js-like files inside the `src` or `lib` dir
  - Except files inside `__tests__` directories and file names ending with `test` or `spec`.

If the defaults are not sufficient for you, for example in an angular project you might want to **exclude** not only the `*.spec.ts` files but other files too, just like the default already does.

It is possible to specify exactly which code blocks to mutate by means of a _mutation range_. This can be done postfixing your file with `:startLine[:startColumn]-endLine[:endColumn]`. Some examples:

- `"src/app.js:1-11"` will mutate lines 1 through 11 inside app.js.
- `"src/app.js:5:4-6:4"` will mutate from line 5, column 4 through line 6 column 4 inside app.js (columns 4 are included).
- `"src/app.js:5-6:4"` will mutate from line 5, column 0 through line 6 column 4 inside app.js (column 4 is included).

_Note:_ It is **not** possible to combine mutation range with a [globbing expression](#usage-of-globbing-expressions-on-options) in the same line.
~~~~~

## testFiles

(lines 531-538 of the source file)

~~~~~
### `testFiles` [`string[]`]

Default: `[]`<br />
Command line: `--testFiles "foo/tests/**/*.spec.js","bar/tests/**/*.test.js"`<br />
Config file: `"testFiles": ["foo/tests/**/*.spec.js", "bar/tests/**/*.test.js"]`

With `testFiles` you can limit which test files are executed during mutation testing. When specified, only tests from these files will be run. This allows you to verify that a module's dedicated unit tests can kill all its mutants independently.",
~~~~~

## testRunner

(lines 543-555 of the source file)

~~~~~
### `testRunner` [`string`]

Default: `'command'`<br />
Command line: `--testRunner karma`<br />
Config file: `"testRunner": "karma"`

With `testRunner` you specify the test runner that Stryker uses to run your tests. The default value is `command`. The command runner runs a configurable bash/cmd command and bases the result on the exit code of that program (0 for success, otherwise failed). You can configure this command via the config file using the `commandRunner: { command: 'npm run mocha' }`. It uses `npm test` as the command by default.

The command test runner can be made to work in any use case, but comes with a performance
penalty, as Stryker cannot do any optimizations and just runs all tests for all mutants.
If possible, you should try to use one of the test runner plugins that hook into your test runner of choice.
For example: install and use the `@stryker-mutator/karma-runner` to use `karma` as a test runner.
~~~~~

## thresholds

(lines 564-578 of the source file)

~~~~~
### `thresholds` [`object`]

Default: `{ high: 80, low: 60, break: null }`<br />
Command line: _none_<br />
Config file: `"thresholds": { "high": 80, "low": 60, "break": null }`

Specify the thresholds for mutation score.

- `mutation score >= high`: Awesome! Reporters should color this green and happy.
- `high > mutation score >= low`: Warning! Reporters should color this orange/yellow. Watch yourself!
- `mutation score < low`: Danger! Reporters should color this in red. You're in danger!
- `mutation score < break`: Error! Stryker will exit with exit code 1, indicating a build failure. No consequence for reporters, though.

It is not allowed to only supply one value of the values (it's all or nothing). However, `high` and `low` values can be the same, making sure colors are either red or green. Set `break` to `null` (default) to never let your build fail.
~~~~~
