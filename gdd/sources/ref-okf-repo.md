---
source: https://github.com/open-knowledge-format/open-knowledge-format
date: 2026-12-08
---

# OKF repository metadata and activity (as of 2026-12-08)

Retrieved with the GitHub REST API (`gh api repos/open-knowledge-format/open-knowledge-format`, `/commits`, `/releases`, `/tags`, `/contributors`, `/issues`) on 2026-12-08. Values copied from the API responses.

## Repository

- full_name: open-knowledge-format/open-knowledge-format
- license (API `license.spdx_id`): Apache-2.0 (file `LICENSE.md`, begins "Apache License / Version 2.0, January 2004")
- created_at: 2026-10-07T10:56:36Z
- pushed_at: 2026-11-18T17:00:27Z
- archived: false
- stargazers_count: 572; forks_count: 34; open_issues_count: 24 (issues + PRs)
- releases: none (API returned an empty list)
- tags: none (API returned an empty list)
- contributors (API): 2 (firat-elbey: 16 commits, amirhormati: 13 commits)
- top-level entries: .agents, .antigravity-plugin, .claude-plugin, .gitignore, CODE_OF_CONDUCT.md, CONTRIBUTING.md, LICENSE.md, README.md, SPEC.md, bundles, connectors, pyproject.toml, samples, skills, src, tests
- Tooling present: `skills/okf-generate/scripts/validate.py` (validator), `skills/okf-consume/scripts/scan.py` (scanner), `src/reference_agent/` (proof-of-concept agent).

## SPEC.md commit history (API, path=SPEC.md)

```
2026-11-18T17:00:25Z  amir.hormati  Update SPEC.md   (removed the sentence: "The key words `MUST`, `MUST NOT`, `REQUIRED`, `SHOULD`, `SHOULD NOT`, `RECOMMENDED`, and `MAY` have the meaning that RFC 2119 gives them.")
2026-11-18T16:59:25Z  amir.hormati  Update SPEC.md   (changed "**Version 0.3 (draft)**" to "**Version 0.3**")
2026-10-23T22:46:31Z  Amir Hormati  Update to OKF v0.3: spec, example bundles, and tooling
2026-08-21T19:31:43Z  Amir Hormati  drop the timestamp conformance bullet from SPEC 11
2026-08-21T19:31:43Z  Amir Hormati  drop the duplicated timestamp conformance prose from SPEC 5
2026-08-21T19:31:43Z  Amir Hormati  make every timestamp an ISO 8601 datetime with an explicit offset
2026-08-15T00:22:13Z  amir.hormati  Restore the full repository contents
```

## Open issues and PRs relevant to an OKF producer/consumer (titles verbatim, number, created date)

- #35 2026-12-06 issue: "Source drift signals (§12.2): a checked-version fingerprint per source, from a month in production"
- #34 2026-12-05 issue: "§5.3: is a verification current when `generated` is present but has no `at`?"
- #32 2026-12-03 issue: "validate.py crashes with TypeError when a frontmatter key is a list"
- #30 2026-12-01 issue: "Use case: a retrieval date for saved sources (no key in §5 fits; `retrieved` gives I203)"
- #28 2026-11-30 issue: "okf-consume: scan.py silently accepts duplicate frontmatter keys and reports the last value, while validate.py rejects the file (E007)"
- #27 2026-11-30 issue: "okf-generate: validate.py checks `## ` lines inside fenced code blocks in log.md as date headings (E005, W118)"
- #23 2026-11-28 issue: "reference-agent: `write_concept_doc` replaces the whole frontmatter, so keeping unknown keys (§4.1) is left to the model"
- #22 2026-11-27 issue: "okf-generate: validate.py rejects actor ids that contain whitespace, which SPEC §7 allows"
- #21 2026-11-27 issue: "okf-generate: validate.py crashes on a Markdown file that is not valid UTF-8"
- #18 2026-11-25 issue: "OKF validator fails on Homebrew Python due to unmanaged PyYAML dependency (PEP 668)"
- #17 2026-11-25 issue: "§5.3: a `verified` event by the same producer as `generated.by` still yields \"machine-confirmed\""
- #16 2026-11-25 issue: "`validate.py` (okf-generate): W115 on a backslash-escaped `]` — CommonMark reads it as no link"
- #15 2026-11-23 issue: "Suggestion: `tasks.md`"
- #11 2026-11-19 issue: "Typed concept relations: a possible extension shape, following §12.2"

## README framing (verbatim)

> OKF is a **universal, vendor-neutral format** for representing knowledge
> as plain markdown files with YAML frontmatter. It is **not tied to any
> particular agent, framework, model provider, or serving system**.

> The agent below is a **proof of concept** demonstrating *one* way to
> produce OKF bundles automatically. The format itself is the
> contribution; this agent and the visualizer exist to make the format
> tangible at both ends — production and consumption.
