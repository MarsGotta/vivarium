---
source: https://github.com/betterleaks/betterleaks/blob/main/README.md
date: 2026-12-08
---

# Betterleaks README (main branch, v2 in release candidate)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Intro and installation note

(lines 1-40 of the source file)

~~~~~
# Betterleaks

<img src="docs/assets/betterleaks-cube-medium.gif" alt="Rotating Betterleaks cube" width="160" height="160" />

Betterleaks is a configurable, fast, and thorough secrets scanner. It is maintained by the folks who made Gitleaks, including the original author.
Check out this series of blog posts to learn how the detection engine works: 1. [Regex is all you need](https://lookingatcomputer.substack.com/p/regex-is-almost-all-you-need), 2. [Rare Not Random](https://lookingatcomputer.substack.com/p/rare-not-random), 3. [Express YourCELf](https://lookingatcomputer.substack.com/p/express-yourcelf-filtering-and-validating), 4. [Better generic secrets detection](https://www.aikido.dev/blog/better-generic-secrets-detection-non-secrets).

Development is supported by
<a href="https://www.aikido.dev"><img src="docs/assets/aikido_log.svg" alt="Aikido Security" width="80" /></a>

### Notable Features

| Feature | Description |
| :--- | :--- |
| **Fast scans** | About **30× the filesystem throughput of Gitleaks** on the full benchmark directory, using scanner-reported MB/s. [See benchmarks](#benchmarks). |
| **Secrets Validation** | Validate if a detected secret is active by making asynchronous HTTP requests directly from within the rule definition using Expr. |
| **Secrets Analysis** | Enrich valid credentials with provider-neutral identity, account, capability, and severity information. |
| **Secrets Revocation** | Optionally revoke secrets. |
| **Expr-based filtering** | Write contextual rule filters that evaluate fragment (data chunks) attributes (like git author, commit message, and file path) and finding data to reduce false positives. |
| **BPE filtering** | Filter out natural language false positives by using BPE tokenization to measure how "rare" or non-human a string is. |
| **New Sources** | Support for sources like GitHub, GitLab, Hugging Face, S3, and more. It's easy to add new sources too!   |
| **Container Images** | Scan all platforms, historical layers, configuration, and embedded attestations, with digest provenance and deleted/overwritten path reporting. See the [container guide](docs/scanning.md#container). |
| **Portability** | Runs on any modern OS/Arch. The small binary can be integrated in any system. |

### Benchmarks

The charts compare Gitleaks v8.30.1 with five Betterleaks releases on an Apple M5 using RE2. The v2 measurements use Betterleaks v2.0.0-rc.16 (`feb20f2a`).

![Filesystem throughput by release. Betterleaks v2 reached 1,460.26 MB/s on the GitLab checkout and 1,158.00 MB/s on the full benchmark directory.](docs/assets/fs-throughput-v2-milestones.svg)

![Git history scan time by release. Gitleaks took 315.94 seconds on GitLab and 14.42 seconds on Rails. Betterleaks v2 took 41.42 and 2.38 seconds, respectively.](docs/assets/git-scan-time-v2-milestones.svg)

### Installation

The `main` branch is for v2 development. V1 maintenance and documentation live on the [`v1.x` branch](https://github.com/betterleaks/betterleaks/tree/v1.x).

Upgrading from v1? See the [v2 migration guide](docs/v2_migration.md) for CLI, config, report, and SDK changes.

Until the first stable v2 release, package managers and the Docker `latest` tag
may still provide v1. Use the migration guide's [release candidate instructions](docs/v2_migration.md#trying-the-release-candidate)
~~~~~
