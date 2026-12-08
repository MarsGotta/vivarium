---
source: https://github.com/pnpm/pnpm.io/blob/main/docs/cli/exec.md
date: 2026-12-08
---

# pnpm exec

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## pnpm exec

(lines 1-26 of the source file)

~~~~~
---
id: exec
title: pnpm exec
---

Execute a shell command in scope of a project.

`node_modules/.bin` is added to the `PATH`, so `pnpm exec` allows executing commands of dependencies. The name of the current package is available through the environment variable `PNPM_PACKAGE_NAME`.

## Examples

If you have Jest as a dependency of your project, there is no need to install Jest globally. Run it with `pnpm exec`:

```sh
pnpm exec jest
```

The `exec` part is actually optional when the command is not in conflict with a builtin pnpm command, so you may also run:

```sh
pnpm jest
```

## Options

pnpm reads its own options up to the command name, before or after the `exec` keyword. Everything after the command name is passed to the executed command.
~~~~~
