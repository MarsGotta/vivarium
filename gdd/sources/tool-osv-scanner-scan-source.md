---
source: https://github.com/google/osv-scanner/blob/main/docs/scan-source.md
date: 2026-12-08
---

# OSV-Scanner: scan source (rendered at https://google.github.io/osv-scanner/usage/scan-source)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Usage and recursive scan

(lines 1-40 of the source file)

~~~~~
---
layout: page
parent: Usage
permalink: /usage/scan-source
nav_order: 2
---

# Project Source Scanning

OSV-Scanner can be used to scan your project source and lockfiles to find vulnerabilities in your dependencies.

```bash
osv-scanner scan source <flags> [paths...]
```

As this is the most common use case of osv-scanner, `scan source` is the default subcommand of osv-scanner, so the above is equivalent to:

```bash
osv-scanner <flags> [paths...]
```

## General use case: scanning a directory

```bash
osv-scanner scan source -r /path/to/your/dir
```

The preceding command will find lockfiles, SBOMs, and git directories in your target directory and use them to determine the dependencies to check against the OSV database for any known vulnerabilities.

The recursive flag `-r` or `--recursive` will tell the scanner to search all subdirectories in addition to the specified directory. It can find additional lockfiles, dependencies, and vulnerabilities. If your project has deeply nested subdirectories, a recursive search may take a long time.

## Ignored files

By default, OSV-Scanner will not scan files that are ignored by `.gitignore` files. All recursively scanned files are matched to a git repository (if it exists) and any matching `.gitignore` files within that repository are taken into account.

There is a [known issue](https://github.com/google/osv-scanner/issues/209) that the parser does not correctly respect repository boundaries.

The `--no-ignore` flag can be used to force the scanner to scan ignored files.

## Excluding Paths
~~~~~

## Specify lockfiles

(lines 117-133 of the source file)

~~~~~
osv-scanner scan source --lockfile=/path/to/your/package-lock.json --lockfile=/path/to/another/Cargo.lock
```

It is possible to specify more than one lockfile at a time; you can also specify how to parse an arbitrary file:

```bash
osv-scanner scan source --lockfile 'requirements.txt:/path/to/your/extra-requirements.txt'
```

The list of supported lockfile formats can be found [here](./supported_languages_and_lockfiles.md).

If the file you are scanning is located in a directory that has a colon in its name,
you can prefix the path to just a colon to explicitly signal to the scanner that
it should infer the parser based on the filename:

```bash
osv-scanner scan source --lockfile ':/path/to/my:projects/package-lock.json'
~~~~~
