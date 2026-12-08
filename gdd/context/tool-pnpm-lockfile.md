---
source: https://github.com/pnpm/pnpm.io/blob/main/docs/lockfile.md
date: 2026-12-08
---

# pnpm lockfile: one or two YAML documents

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Two-document lockfile and how to read it

(lines 1-105 of the source file)

~~~~~
---
id: lockfile
title: Reading `pnpm-lock.yaml`
---

`pnpm-lock.yaml` is a YAML file, but it is not always a **single** YAML
document. Depending on what the project uses, pnpm writes either one document
or two:

| Document | Contents |
| --- | --- |
| The **boot document** (first, when present) | [Config dependencies] and the pnpm version resolved for the project, under `configDependencies` and `packageManagerDependencies`, with the `packages` and `snapshots` entries they need |
| The **project lockfile** (last, always present) | The project's own dependency graph: `importers` with their `dependencies`, and the matching `packages` and `snapshots` |

Both documents declare the same `lockfileVersion`. That field describes the
schema of the entries inside a document, not how many documents the file
contains, so it does not change when the boot document appears.

This page is for tools that read `pnpm-lock.yaml`: vulnerability scanners,
SBOM generators, dependency graph builders, and dependency update bots. If you
only use pnpm, you don't need to care about any of this. The keys and entries
inside a document are specified in [Lockfile format](./lockfile-format.md).

A two-document lockfile looks like this:

```yaml title="pnpm-lock.yaml"
---
lockfileVersion: '9.0'

importers:

  .:
    configDependencies: {}
    packageManagerDependencies:
      pnpm:
        specifier: 12.3.4
        version: 12.3.4

packages:
  # pnpm and its platform binaries
snapshots:
  # ...
---
lockfileVersion: '9.0'

settings:
  autoInstallPeers: true

importers:

  .:
    dependencies:
      react:
        specifier: ^19.0.0
        version: 19.0.0

packages:
  # every package in the project's dependency graph
snapshots:
  # ...
```

## Which document you need

That depends on what your tool is for:

- **The project's dependency graph**: dependency update bots, graph builders,
  anything that asks "what does this project depend on": the **last** document.
- **Everything the lockfile installs**: vulnerability scanners and SBOM
  generators: **every** document. Config dependencies are real npm packages,
  installed into `node_modules/.pnpm-config`, and they appear only in the boot
  document.

Either way, load the file with a multi-document API. A single-document one
(`load()` in js-yaml, `yaml.safe_load` in Python, `yaml.Unmarshal` into one
value in Go) either raises an error or silently gives you the first document,
which, in a two-document lockfile, is the boot document.

### The project's dependency graph

Take the last document:

```js
import { readFile } from 'node:fs/promises'
import { loadAll } from 'js-yaml'

const lockfile = loadAll(await readFile('pnpm-lock.yaml', 'utf8')).at(-1)
```

This is correct for both shapes, and for every `pnpm-lock.yaml` pnpm has ever
written.

If you would rather detect the layout than always take the last document, a
file whose first line is `---` has a boot document. pnpm writes that leading
marker only when it writes two documents.

### Everything the lockfile installs

Read every document and union what you find in each:

```js
const documents = loadAll(await readFile('pnpm-lock.yaml', 'utf8'))
const installed = documents.flatMap((doc) => Object.keys(doc.packages ?? {}))
```
~~~~~
