---
source: https://github.com/google/osv-scalibr/issues/2351
date: 2026-12-08
---

# osv-scalibr #2351: pnpm extractor read only the first YAML document

Retrieved 2026-12-08 by GitHub REST API (`gh api`). Excerpts below are verbatim; only the headings and the line references are added.

The fixing PR google/osv-scalibr#2385 ("Support pnpm lockfiles with a separate YAML document for the devEngines metadata") shows merged_at 2026-08-28T17:20:54Z in the GitHub search API on 2026-12-08.

## Issue

~~~~~
#2351 pnpm extractor reads only the first YAML document, missing all dependencies in a two-document pnpm-lock.yaml
state: closed (completed), created 2026-08-11T08:50:57Z, closed 2026-09-15T01:18:11Z
~~~~~

## Last comments

~~~~~
tayfuryldz (2026-09-15T01:10:53Z):
I synced current `main` before starting and found that this case has already been fixed by #2385 (`87a1418f`). That change switched the extractor to decode the full YAML stream and added `multi-document.v9.yaml` regression coverage containing packages in both documents.

I verified the current tree locally:
- `go test ./extractor/filesystem/language/javascript/pnpmlock -run 'TestExtractor_Extract_v9/multi_document' -count=1` — pass
- `go test ./extractor/filesystem/language/javascript/pnpmlock -count=1` — pass

So I won't open a duplicate PR. This issue appears resolved by #2385; happy to follow up if there is a remaining pnpm 12-specific edge case that the existing multi-document coverage does not exercise.


---

G-Rath (2026-09-15T01:18:11Z):
ah cool, I did think I'd seen something like that but didn't manage to find it yesterday - thanks all the same!
~~~~~
