---
source: https://github.com/typescript-eslint/typescript-eslint/issues/13196
date: 2026-12-08
---

# typescript-eslint #13196: Support TypeScript 7.0 (closed as duplicate)

Retrieved 2026-12-08 by GitHub REST API (`gh api`), issue body and comments as stored. Excerpts below are verbatim; only the headings and the line references are added.

## Issue

~~~~~
#13196 Support TypeScript 7.0
state: closed (not_planned), created 2026-11-14T12:36:37Z, closed 2026-11-14T22:36:31Z

### Current behavior

With `typescript-eslint` 8.72.2 and TypeScript 7.0.2, running ESLint fails immediately with:

```text
typescript-eslint does not support TS 7.0.
```

The published peer dependency range for the TypeScript ESLint packages is `>=4.8.4 <6.1.0`, so TypeScript 7.0 is excluded.

### Expected behavior

Please add support for TypeScript 7.0 when feasible, or clarify the expected compatibility timeline and supported TypeScript version range in the documentation. Until then, a clear recommendation for the compatible TypeScript version would help users avoid install-time lint failures.

### Reproduction

Use `typescript-eslint` 8.72.2 with TypeScript 7.0.2 and run ESLint on a TypeScript project. ESLint exits before linting because the TypeScript version is rejected.

~~~~~

## Comments

~~~~~
OlivierZal (2026-11-14T15:41:53Z):
There's a pinned issue: https://github.com/typescript-eslint/typescript-eslint/issues/10940

---

bradzacher (2026-11-14T22:36:29Z):
Duplicate of https://github.com/typescript-eslint/typescript-eslint/issues/10940

Have you considered using the issue search? 
~~~~~
