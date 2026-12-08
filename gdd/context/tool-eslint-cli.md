---
source: https://github.com/eslint/eslint/blob/main/docs/src/use/command-line-interface.md
date: 2026-12-08
---

# ESLint CLI: --config, --max-warnings, ignored files, no patterns

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## --config

(lines 174-189 of the source file)

~~~~~
#### `-c`, `--config`

This option allows you to specify an additional configuration file for ESLint (see [Configure ESLint](configure/) for more).

- **Argument Type**: String. Path to file.
- **Multiple Arguments**: No

##### `-c`, `--config` example

{{ npx_tabs ({
    package: "eslint",
    args: ["-c", "~/my.eslint.config.js", "file.js"]
}) }}

This example uses the configuration file at `~/my.eslint.config.js`, which is used instead of searching for an `eslint.config.js` file.
~~~~~

## --max-warnings

(lines 498-517 of the source file)

~~~~~
#### `--max-warnings`

This option allows you to specify a warning threshold, which can be used to force ESLint to exit with an error status if there are too many warning-level rule violations in your project.

- **Argument Type**: Integer. The maximum number of warnings to allow. To prevent this behavior, do not use this option or specify `-1` as the argument.
- **Multiple Arguments**: No

Normally, if ESLint runs and finds no errors (only warnings), it exits with a success exit status. However, if `--max-warnings` is specified and the total warning count is greater than the specified threshold, ESLint exits with an error status.

::: important
When used alongside `--quiet`, this will cause rules marked as warn to still be run, but not reported.
:::

##### `--max-warnings` example

{{ npx_tabs ({
    package: "eslint",
    args: ["--max-warnings", "10", "file.js"]
}) }}
~~~~~

## --no-warn-ignored

(lines 896-901 of the source file)

~~~~~
#### `--no-warn-ignored`

This option suppresses both `File ignored by default` and `File ignored because of a matching ignore pattern` warnings when an ignored filename is passed explicitly. It is useful when paired with `--max-warnings 0` as it will prevent exit code 1 due to the aforementioned warning.

- **Argument Type**: No argument.
~~~~~

## --pass-on-no-patterns

(lines 909-914 of the source file)

~~~~~
#### `--pass-on-no-patterns`

This option allows ESLint to exit with code 0 when no file or directory patterns are passed. Without this option, ESLint assumes you want to use `.` as the pattern.

- **Argument Type**: No argument.
~~~~~
