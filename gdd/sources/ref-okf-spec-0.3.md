---
source: https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md
date: 2026-12-08
---

# OKF SPEC.md, version 0.3 (verbatim excerpts)

Fetched from https://raw.githubusercontent.com/open-knowledge-format/open-knowledge-format/main/SPEC.md on 2026-12-08 (53,835 bytes). Last commit touching SPEC.md: 2026-11-18 ("Update SPEC.md": removed "(draft)" from the version line and removed the RFC 2119 key-words sentence). Line numbers refer to that fetched copy.

## Header (lines 1-9)

# Open Knowledge Format (OKF)

**Version 0.3**

OKF is an open format for *knowledge*: the metadata, context, and curated insight about data and systems. People and agents can read it. People write it, agents generate it, organizations exchange it, and people and agents consume it.

The format is intentionally minimal: a directory of Markdown files with YAML frontmatter. OKF has no schema registry, no central authority, and no required tools. If you can `cat` a file, you can read OKF. If you can `git clone` a repository, you can ship it.

This document is self-contained. It specifies all that is necessary to produce and consume OKF v0.3. §13 gives a summary of the changes from v0.2. Appendix B gives a summary of the changes from v0.1 to v0.2.

## §2 Terminology: Concept, Concept ID, Asset, Link, Extension key (excerpt)

- **Concept**: One unit of knowledge in a bundle. A concept is one Markdown document (§3.2). It can describe a tangible asset (a table, an API), an abstract idea (a metric, a business process), or a thing between these two.
- **Concept ID**: The path of the concept's file within the bundle, with the `.md` suffix removed.
- **Asset**: A file in a bundle whose name does not end in `.md`, for example an image or attester code (§3.2). An asset is not a concept.
- **Frontmatter**: A YAML metadata block at the start of a Markdown file, between two `---` lines (§4).
- **Body**: All of the file after the frontmatter.
- **Link**: A standard Markdown link from one concept to a different concept. A link asserts an untyped, directed relationship. Only the directory tree gives the implicit parent/child structure.
- **Extension key**: A frontmatter key that this specification does not define (§4.1).

## §3 Bundle structure and §3.1 Reserved filenames, §3.2 Concepts (lines 74-116)

## 3. Bundle structure

A bundle is a directory tree of Markdown files. The directory structure does not depend on the domain. Producers organize concepts in the way that is best for the knowledge.

```
path/to/bundle/                 # The bundle root.
  index.md                      # Optional. Directory listing, and bundle metadata (§8).
  log.md                        # Optional. Chronological history of changes (§9).
  <concept>.md                  # A concept at the bundle root.
  <asset>                       # Optional. An image, code, or other non-Markdown file.
  <subdirectory>/               # Subdirectories organize concepts into groups.
    index.md
    <concept>.md
    <subdirectory>/
      ...
```

A bundle MAY be distributed as:

- A git repository (RECOMMENDED, because git supplies history, attribution, and diffs).
- A tarball or zip archive of the directory.
- A subdirectory in a larger repository.

### 3.1 Reserved filenames

These filenames have a defined meaning at all levels of the hierarchy. Producers MUST NOT use them for concepts. Consumers MUST NOT treat them as concepts, whatever frontmatter they contain.

| Filename | Purpose |
| :---- | :---- |
| `index.md` | Directory listing and bundle metadata. See §8. |
| `log.md` | History of changes. See §9. |

Tags are first-class through the `tags` frontmatter field (§4.1). OKF does not specify a file format that collects documents by tag. A consumer that shows a tag view can make one when it reads the bundle, from a scan of frontmatter.

### 3.2 Concepts, assets, and other files

A consumer uses these rules to find the concepts in a bundle:

1. A file whose name ends in `.md`, that is not reserved (§3.1), and that has frontmatter with a non-empty `type` (§4.1) is a concept.
2. A `.md` file that has no frontmatter, or no `type` in its frontmatter, is not a concept. Consumers skip it. It does not affect conformance. Validators SHOULD warn about it. This rule lets a bundle contain files such as `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, and `SKILL.md`.
3. A file whose name does not end in `.md` is an asset. An asset MAY be the target of a link or of a path field. A body MAY embed an image asset. An asset is not a concept.
4. Files and directories whose names start with `.` are not part of the bundle.
5. A consumer reads only the files under the bundle root. It does not follow symbolic links that go out of the bundle root.

## §4 Concept documents, frontmatter syntax, §4.1 Frontmatter, Extensions, §4.2 Body (lines 120-182)

## 4. Concept documents

Each concept is a UTF-8 Markdown file with two parts:

1. A **YAML frontmatter block**.
2. A **Markdown body** with free-form content.

**Frontmatter syntax.** These rules make sure that all tools read the same values:

- The file MUST start with a line that is exactly `---`.
- The block ends at the next line that is exactly `---`.
- The frontmatter MUST parse as a YAML 1.2 mapping with the core schema.
- Producers MUST NOT write duplicate keys. Consumers MAY reject frontmatter that has duplicate keys.
- Producers SHOULD quote values that look like numbers or booleans, for example `okf_version: "0.3"`.
- Producers SHOULD NOT use custom YAML tags.
- A producer that modifies an existing file SHOULD NOT re-serialize values that it did not change. This keeps diffs small.

### 4.1 Frontmatter

```
---
type: <Type name>                  # REQUIRED
title: <Optional display name>
description: <Optional one-line summary>
resource: <Optional canonical URI of the underlying asset>
tags: [<tag>, <tag>, ...]          # Optional
# ... provenance, trust, lifecycle, and computation families (see §5, §10)
# ... extension keys (see "Extensions" below)
---
```

**Required:**

- `type`: A short string that identifies the kind of concept. Consumers use it for routing, filtering, and presentation. Example values: `BigQuery Table`, `BigQuery Dataset`, `API Endpoint`, `Metric`, `Playbook`, `Reference`, `Attested Computation`.

  OKF does not register type values centrally. Consumers MUST accept unknown types. Usually, a consumer treats an unknown type as a generic concept.

`type` is the only key that is always required. A concept that has only `type` is fully conformant (§11).

**Optional:**

- `title`: A display name for humans. If `title` is absent, consumers MAY make a title from the filename.
- `description`: One sentence about the concept. `index.md` generators, search snippets, and previews use it.
- `resource`: A URI that uniquely identifies the underlying asset that the concept describes. Concepts about abstract ideas do not have a `resource`.
- `tags`: A YAML list of short strings for cross-cutting categories.

The optional **provenance**, **trust**, and **lifecycle** families (§5) and the **computation** fields of Attested Computation concepts (§10) can also occur.

**Extensions.** Producers MAY add keys at any level, also inside mappings that this specification defines (for example a `sources` entry, `generated`, a `verified` entry, `executor`, or `attester`). Consumers MUST NOT reject documents that contain unknown keys. A producer that modifies an existing file MUST keep the keys that it does not know. Future OKF versions will not define keys that start with `x-`. Producers SHOULD name their own keys `x-<producer>-<name>`, for example `x-acme-owner`. OKF does not keep a registry of these names.

### 4.2 Body

The body is CommonMark, with GitHub Flavored Markdown (GFM) tables and footnotes in the common `[^label]` form. Producers SHOULD NOT depend on other extensions.

No body sections are required. These headings have a **conventional** meaning:

| Heading | Purpose |
| :---- | :---- |
| `# Schema` | A structured description of the columns or fields of an asset. |
| `# Examples` | Concrete usage examples, frequently as fenced code blocks. |
| `# Computation` | The sanctioned computation of an Attested Computation. See §10.3. |

To attribute one claim to an external source, use a Markdown footnote whose label is the `id` of a `sources` entry (§5.1). Do not use a list of citations in the body.

## §5 Timestamps (lines 240-250)

These frontmatter families answer three questions from frontmatter only: "Where did this come from?", "How much can I trust it?", and "Is it still current?". All families are optional. When a family is absent, this also has a meaning: a consumer can tell an unverified concept from a verified concept. But a consumer never rejects an unverified concept (§11).

**Timestamps.** The timestamp keys are `generated.at`, `verified[].at`, `stale_after`, `sources[].last_modified`, `usage_window.from`, and `usage_window.to`. Each value has one of two forms from RFC 3339 (a profile of ISO 8601). No other form is valid.

| Form | RFC 3339 rule | Example | Meaning |
| :---- | :---- | :---- | :---- |
| Date-time | `date-time` | `"2026-06-30T14:00:00Z"` | That instant. |
| Date only | `full-date` | `"2026-06-30"` | The start of that day in UTC (`2026-06-30T00:00:00Z`). |

- Consumers MUST accept a quoted string and a YAML-native timestamp. A YAML-native date value means the start of that day in UTC.
- Producers SHOULD use the date-time form for `generated.at` and `verified[].at`, because consumers compare these two values (§5.3).

## §5.1 Provenance: sources (lines 252-295)

### 5.1 Provenance: `sources`

`sources` records the materials that a concept derives from. A source can be external or internal to the bundle.

```
sources:
  - id: ga4-schema
    resource: https://developers.google.com/analytics/bigquery/export-schema
    title: GA4 BigQuery Export schema
    author: "team:ga4-docs"
    usage_count: 5000
    last_modified: "2026-05-30T00:00:00Z"
usage_window: { from: "2026-06-01T00:00:00Z", to: "2026-06-30T00:00:00Z" }
```

Each `sources` entry has these keys:

- `resource`: REQUIRED in an entry. The value is one of these:
  - A concrete artifact that a consumer can follow: an absolute URL, or a path in the bundle (§6.2).
  - A population or scope descriptor that a consumer cannot follow, for example `all queries in BigQuery project X`.
- `id`: Optional. A stable key that attributes individual claims (see "Per-claim attribution" below). It SHOULD be present when the body cites the source.
- `title`: Optional. A label for humans.
- The optional credibility signals `author`, `usage_count`, and `last_modified`. The next paragraphs describe them.

**Source credibility signals.** OKF records objective signals for each source. A consumer uses them to decide how much to trust a concept, from the sources that the concept came from. OKF does not store a credibility score, for three reasons: a score is subjective, it is not portable between consumers, and it becomes stale. A consumer *infers* credibility from the signals, in the same way that it calculates trust tiers (§5.3). Each signal is optional and is a key of a `sources` entry:

- `author`: Who or what made the source, as an actor (§7). An authority signal.
- `usage_count`: How frequently something used `resource` (dashboard views, query runs, page reads) during `usage_window`. An adoption and liveness signal. For one artifact, it is the use count of that artifact. For a scope descriptor, it is the number of uses in the scope that touch the concept.
- `last_modified`: When the source itself last changed. A recency signal. It is different from `generated.at` (§5.2), which records the last meaningful change to the concept content.
- `usage_window`: A sibling of `sources`, written one time. It gives the `{ from, to }` time range for each `usage_count`. One entry MAY have its own `usage_window`, which then applies to that entry only.

`usage_count` is a coarse signal. You can compare it at the level of "alive or dead" and of order of magnitude. You can also compare it with the history of the same source. Do not use it as a precise ranking across different kinds of use: the runs of a scheduled query and the deliberate dashboard views of a human do not have equal weight. Consumers SHOULD read it as liveness and trend, not as a score.

Links and path fields express lineage. OKF has no dedicated lineage field. When a `resource` refers to a different concept in the bundle, the derivation edge is already in the bundle graph (§6.4). Thus a consumer MAY read the `sources` of that concept recursively and let credibility propagate. External leaf sources have only their own signals. Deeper lineage (an explicit external `derived_from`, or data lineage) is out of scope for v0.3.

**Per-claim attribution.** To attribute a specific claim, use a Markdown footnote whose label is a `sources[].id`:

```
The `events_` table is sharded daily as `events_YYYYMMDD`.[^ga4-schema]

[^ga4-schema]: GA4 BigQuery Export schema
```

The footnote label is the join key into `sources`. Consumers find the attribution through the matching entry. They do not parse the footnote text. Labels use a key, not a position (`sources[0]`), because agents rewrite these documents frequently. When the list order changes, a position gives the wrong attribution and nothing shows the error. A stable `id` stays correct.

## §5.2 Trust: generated and verified, §5.3 Trust tiers (lines 297-335)

### 5.2 Trust: `generated` and `verified`

`generated` records how the current content was made. `verified` records who or what confirmed the content against its sources or its `resource`. OKF keeps these two fields separate, because the actor that *wrote* a concept is not necessarily the actor that *confirmed* it.

```
generated: { by: reference_agent/gemini-2.5-pro, at: "2026-06-20T22:53:05Z" }
```

- `generated.by`: REQUIRED in `generated`. An actor (§7).
- `generated.at`: The time of the last meaningful change to the content. A trivial edit (format, whitespace, link repair) does not change `generated.at`. Consumers use `generated.at` to decide if a verification is current (§5.3). Only `stale_after` (§5.5) decides freshness.

```
verified:
  - { by: "human:ahormati", at: "2026-06-25T09:00:00Z" }
  - { by: "process:finance-nightly", at: "2026-06-26T02:00:00Z" }
```

- `verified`: A list of verification events. Each event has `by` (an actor) and `at` (a timestamp). Both keys are REQUIRED in an event. Consumers ignore an event that does not have both. More than one event records independent checks, for example a human sign-off and a nightly process. The most recent check is the event with the latest `at`.
- A producer MAY write one verifier as one `{ by, at }` mapping without the list dash. Consumers MUST treat a bare mapping as a list with one item:

```
verified: { by: "human:ahormati", at: "2026-06-25T09:00:00Z" }
```

Content can change without a new confirmation, and a person or a process can confirm facts again without a new generation. §5.3 tells how a consumer uses the two fields together.

### 5.3 Trust tiers

A verification event is **current** when its `at` is equal to or later than `generated.at`, or when `generated` is absent. Consumers MUST calculate the trust tier only from current events. Earlier events stay in the file as history. Consumers MAY show them, for example as "verified before the last change".

Consumers calculate a trust tier from the current events, from lowest to highest:

- No current event ⇒ **unverified**.
- Current events from non-`human:` actors only ⇒ **machine-confirmed**.
- A current event from a `human:<id>` actor ⇒ **human-reviewed**.

This rule is important in a corpus that agents maintain. When an agent rewrites a concept after a human review, the human did not read the new text. Thus the concept is not human-reviewed until a human confirms it again.

A concept with no trust frontmatter is still consumable. Consumers MUST NOT reject it (§11). Trust tiers are advisory signals, not access control.

## §5.4 Lifecycle: status and superseded_by, §5.5 stale_after (lines 337-369)

### 5.4 Lifecycle: `status` and `superseded_by`

```
status: stable        # draft | stable | deprecated
```

- `draft`: Not yet reviewed. Possibly incomplete.
- `stable`: The default. Ready for consumption.
- `deprecated`: Kept for links and history. Not current.

When `status` is absent, the value is `stable`. A value that is not in this list is not `stable`. Consumers that filter to current knowledge exclude the concept. Consumers SHOULD show the raw value (§11.2).

```
status: deprecated
superseded_by: /metrics/gross-margin.md
```

- `superseded_by`: Optional. One path (§6.2) to the concept that replaces this concept. It has a meaning only with `status: deprecated`. Consumers that filter results to current knowledge SHOULD follow it, and give the replacement concept.

**Retire or move a concept (informative).** To retire a concept, keep the file and set `status: deprecated`. When a replacement exists, add `superseded_by`. When you move or rename a concept, keep a short deprecated concept at the old path, with `superseded_by` set to the new path. Then links and stored references to the old path continue to work.

### 5.5 Lifecycle: `stale_after`

```
stale_after: "2026-09-23T00:00:00Z"   # content is stale on or after this instant
```

Optional. An absolute instant. A concept is stale when `now >= stale_after`. OKF uses an absolute instant, not a relative TTL. Thus the staleness decision is a plain comparison, and it does not depend on when a consumer read the concept.

- Stale means that a person or a process must check the content again. It does not mean that the content is false.
- Omit `stale_after` when no review date is known. Do not invent one.
- An empty or null `stale_after` is the same as an absent key (§11.2).
- A consumer MUST NOT treat a `stale_after` value that it cannot parse as fresh. It SHOULD show the value as malformed.

## §6 Links and paths, §6.1 Links between concepts, §6.2 Path fields, §6.3, §6.4 (lines 373-417)

## 6. Links and paths

Links (§6.1) and path fields (§6.2) refer to other files with the same rules.

**Resolution.** A consumer resolves a link target or a path field value with these rules:

1. A value with a URI scheme (for example `https:`) is an absolute URL.
2. A value that starts with `/` resolves from the bundle root.
3. Any other value resolves from the directory of the file that contains it.

Both in-bundle forms (rules 2 and 3) are valid. Consumers MUST resolve both forms. A value that resolves to a location outside the bundle root is external. Consumers MUST NOT read it from the local file system.

**Identifiers.** Link targets and path field values are URI references (RFC 3986). A value that contains a space or another reserved character MUST be percent-encoded, for example `my%20concept.md`. Paths are case-sensitive. Producers SHOULD NOT make two paths that differ only by case.

### 6.1 Links between concepts

A concept MAY link to other concepts with standard Markdown links. The target resolves as §6 tells:

```
See the [neighboring concept](./other.md).
See the [customers table](/tables/customers.md) for the join key.
```

A link refers to a concept when its target, without a `#fragment`, resolves (§6) to a concept file (§3.2). A link to an asset, a directory, or a file that is not a concept is valid, but it does not refer to a concept.

**Meaning of a link.** A link from concept A to concept B asserts a *relationship*. The text near the link tells the specific kind (references, joins-with, depends-on). The link itself does not. Consumers that make a graph view usually treat all links as directed edges of an untyped relationship. Only `[text](target)` links (and reference-style links) are links. Other syntaxes, for example `[[wikilinks]]`, are not links in OKF.

Consumers MUST accept broken links. A link whose target is not in the bundle is not malformed. It can be knowledge that nobody has written yet.

### 6.2 Path fields

These fields contain a path or a URI: `resource`, `sources[].resource`, `computation`, `executor.resource`, `attester.resource` (§10), and `superseded_by` (§5.4). Their values resolve as §6 tells. A `sources[].resource` can be a scope descriptor (§5.1). In that case, it is not a path.

**Compatibility with v0.2.** If a path field value without a leading `/` does not resolve from the directory of its file, and the bundle declares `okf_version` 0.2 or earlier or declares no version, a consumer MAY try to resolve the value from the bundle root.

### 6.3 The `references/` convention

A `references/` subdirectory is a conventional location for copies of external material, run instructions, and code. Sources, executors, and attesters frequently refer to it, for example `/references/attesters/sql-equality.py`. It is only a naming convention. It is not a requirement, and other concepts can also be in it.

### 6.4 The bundle graph

The bundle graph has two kinds of directed edges:

- A link (§6.1) from a concept to a concept in the bundle.
- A path field (§6.2) that resolves to a concept in the bundle. The edge goes from the concept that contains the field to the target.

## §7 Actor convention (lines 421-436)

## 7. Actor convention

Fields that record an identity (`generated.by`, `verified[].by`, and `sources[].author`) use one actor convention. An actor has one of two forms:

- `<producer>/<version>` for agents and tools, for example `reference_agent/gemini-2.5-pro`.
- `<scheme>:<id>` for other actors. The `id` is an opaque string. OKF defines these schemes:

| Scheme | Meaning | Example |
| :---- | :---- | :---- |
| `human:` | A person. | `human:ahormati` |
| `team:` | A group of people. | `team:finance-fpa` |
| `process:` | An automated process. | `process:finance-nightly` |

Producers MAY use other schemes. Consumers MUST accept other schemes and treat them as non-human.

Only the `human:` scheme gives the human-reviewed trust tier (§5.3). Thus producers MUST use `human:` for content that a person wrote or confirmed. A `team:` actor in `verified` gives the machine-confirmed tier, because a team name does not identify the person who did the check.

## §8 Index files, §8.1 Bundle metadata (lines 440-479)

## 8. Index files

An `index.md` file MAY be in any directory, also the bundle root. It lists the contents of the directory to support **progressive disclosure**: a human or an agent can see what is available before they open individual documents.

An index file in a subdirectory has no frontmatter. A bundle-root `index.md` MAY have frontmatter (§8.1). The body has one or more sections. Each section groups entries under a heading:

```
# Section / Group Heading

* [Title 1](relative-url-1) - short description of item 1
* [Title 2](relative-url-2) - short description of item 2

# Another Section

* [Subdirectory](subdir/) - short description of the subdirectory
```

Entries SHOULD include the `description` from the frontmatter of the linked concept. Producers MAY generate `index.md` automatically. Consumers MAY make one when they read a directory that has no `index.md`.

### 8.1 Bundle metadata

A bundle-root `index.md` MAY have frontmatter with these optional keys:

```
---
okf_version: "0.3"
title: Acme retail analytics
description: Tables, metrics, and sanctioned computations for Acme retail. Use it for sales and margin questions.
license: CC-BY-4.0
---
```

- `okf_version`: The OKF version that the bundle uses (§12). A quoted string.
- `title`: A display name for the bundle.
- `description`: One sentence about the scope of the bundle and when to use it. An agent that has access to many bundles can read this sentence to select a bundle.
- `license`: The license of the bundle content, as an SPDX expression or as a path (§6.2) to a license file in the bundle.

Extension keys (§4.1) are also permitted. These keys apply to the bundle. They do not apply to the concepts in it.

A producer that regenerates `index.md` MUST keep the existing frontmatter of the bundle-root `index.md`. Producers SHOULD put a bundle-root `index.md` with `okf_version` in each bundle.

## §9 Log files (lines 483-500)

## 9. Log files

A `log.md` file MAY be at any level of the hierarchy. It records the history of changes in that scope. The format is a flat list of entries that are grouped by date, with the newest date first:

```
# Directory Update Log

## 2026-05-22
* **Update**: Added a BigQuery table reference for [Customer Metrics](tables/customer-metrics.md).
* **Creation**: Established the [Dataplex Playbook](playbooks/dataplex.md).

## 2026-05-15
* **Initialization**: Created foundational directory structure.
```

- Date headings MUST use the ISO 8601 `YYYY-MM-DD` form.
- Log entries are prose. The bold word at the start (`**Update**`, `**Creation**`, `**Deprecation**`) is a convention, not a requirement.
- `log.md` has no frontmatter.

## §11 Conformance (lines 650-691)

## 11. Conformance

### 11.1 Bundle conformance

A bundle is **conformant** with OKF v0.3 when:

1. Each frontmatter block in a `.md` file under the bundle root (§3.2) parses as a YAML mapping (§4).
2. Each reserved file (`index.md`, `log.md`) agrees with §8 and §9 when it is present.

A `.md` file without frontmatter or without `type` is not a concept (§3.2). It does not make the bundle non-conformant.

### 11.2 Consumer rules

Consumers:

- MUST resolve both in-bundle forms of links and path fields (§6).
- MUST NOT read a value that resolves outside the bundle root from the local file system (§6).
- MUST NOT treat `index.md` or `log.md` as concepts (§3.1).
- MUST NOT reject keys that they do not know, at any level (§4.1).
- MUST NOT treat a `stale_after` value that they cannot parse as fresh (§5.5).
- MUST NOT show a value as attested without `runtime` and `attester` (§10.2).
- MUST NOT reject a concept because an optional family is missing (§5.3).
- MUST calculate trust tiers only from current verification events (§5.3).
- SHOULD calculate staleness only from `stale_after` (§5.5).
- SHOULD show a failed attestation, and not silently drop it (§10.5).

Consumers apply these rules to values that are absent, empty, or have an unexpected shape:

1. A null value, an empty string, and an empty list are the same as an absent key.
2. Where a field is a list (`tags`, `sources`, `verified`, `parameters`), consumers MUST accept one item as a list with one item. A scalar `tags` value is one tag. Consumers MUST NOT split it at commas.
3. Consumers ignore an entry of a family that does not have its REQUIRED key, and SHOULD warn about it.
4. When a key that this specification defines has a value that is not in its defined vocabulary, the consumer keeps the value and MAY warn. For an unknown `status` value, see §5.4.

In all of these cases, the bundle stays conformant.

Consumers MUST NOT reject a bundle because of:

- Missing optional frontmatter fields.
- Unknown `type` values.
- Unknown extension keys.
- Broken links.
- Missing `index.md` files.

## §12 Versioning, §12.2 Considered and deferred (lines 695-722)

## 12. Versioning

This document specifies OKF version **0.3**. OKF versions have the form `<major>.<minor>`.

- **Before 1.0**, a minor version MAY contain breaking changes. The "Changes" section (§13) MUST list each breaking change, with a consumer fallback where one exists.
- **From 1.0**, a minor version contains only backward-compatible additions (new optional fields, new conventional headings). Only a major version can contain breaking changes.
- A **breaking change** is the removal of a field, the rename of a field, a definition of a field that conflicts with its earlier definition, or a change to how a consumer reads an existing value.
- After the release of a version, a change to its normative text requires a new version.

A bundle MAY declare its version with `okf_version` in the frontmatter of the bundle-root `index.md` (§8.1). A consumer that does not know the declared version SHOULD try best-effort consumption. It SHOULD NOT refuse the bundle.

### 12.1 Bundles from earlier versions

A consumer that reads a bundle that declares `okf_version` 0.2 or earlier, or that declares no version, MAY apply these fallbacks:

- A path field without a leading `/` that does not resolve from its file MAY resolve from the bundle root (§6.2).
- The v0.1 fallbacks in Appendix B (`timestamp`, `# Citations`).

### 12.2 Considered and deferred

These items stay for a future version:

- The full runtime protocol: the wire formats of receipts and verdicts, and the attestation lifecycle around a run.
- The attester ABI, portability, and sandboxes. These will possibly come with future work on serving and Skills.
- Attestation caches.
- Semantic-layer templates (Looker, dbt), where the attester compares a model and its binding, not SQL text.
- Typed relationships between concepts. Use links, path fields (§6.4), and extension keys (§4.1) until the community agrees on one form.
- Validity windows, source drift signals, and a `refuted` verification event. Use extension keys until the community agrees on one form.

## §13 Changes from v0.2 (breaking changes table, lines 726-735)

## 13. Changes from v0.2

v0.3 makes the v0.2 text precise. It also adds three optional capabilities. Under the rules of §12, v0.3 has two breaking changes. Both alter how a consumer reads a v0.2 value. §13.1 lists them, with their fallbacks.

### 13.1 Breaking changes

| Change | Effect on v0.2 bundles | Fallback |
| :---- | :---- | :---- |
| A path field without a leading `/` resolves from the directory of its file (§6.2). | Bare paths that the v0.2 examples wrote from the bundle root do not resolve. | §12.1: try the bundle root. |
| Only current verification events give the trust tier (§5.3). | Some concepts go from human-reviewed to a lower tier. | None necessary. The tier can only go down, which is the safe direction. |

## Note

§10 (Attested computations) is not excerpted here; it defines `type: Attested Computation` with `runtime`, `parameters`, `computation`, `executor`, `attester`, which are not needed for Vivarium roots.
