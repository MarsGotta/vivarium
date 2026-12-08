---
source: https://github.com/vitest-dev/vitest/blob/main/docs/guide/cli-generated.md
date: 2026-12-08
---

# Vitest CLI options: config, browser.enabled, environment, passWithNoTests, changed

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## config

(lines 8-13 of the source file)

~~~~~
### config

- **CLI:** `-c, --config <path>`

Path to config file
~~~~~

## browser.enabled

(lines 343-349 of the source file)

~~~~~
### browser.enabled

- **CLI:** `--browser.enabled`
- **Config:** [browser.enabled](/config/browser/enabled)

Run tests in the browser. Equivalent to `--browser.enabled` (default: `false`)
~~~~~

## environment / passWithNoTests

(lines 489-502 of the source file)

~~~~~
### environment

- **CLI:** `--environment <name>`
- **Config:** [environment](/config/environment)

Specify runner environment, if not running in the browser (default: `node`)

### passWithNoTests

- **CLI:** `--passWithNoTests`
- **Config:** [passWithNoTests](/config/passwithnotests)

Pass when no tests are found
~~~~~

## changed

(lines 531-537 of the source file)

~~~~~
### changed

- **CLI:** `--changed [since]`
- **Config:** [changed](/config/changed)

Run tests that are affected by the changed files (default: `false`)
~~~~~
