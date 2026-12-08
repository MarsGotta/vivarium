---
source: "https://angular.dev/reference/versions (raw: https://github.com/angular/angular/blob/main/adev/src/content/reference/versions.md, last commit 040df751c4, 2026-12-02)"
date: 2026-12-08
---

# Angular version compatibility and browser support

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source at branch main. Excerpts below are verbatim; only the headings and the line references are added.

## Actively supported versions

(lines 1-13 of the source file)

~~~~~
# Version compatibility

The following tables describe the versions of Node.js, TypeScript, and RxJS that each version of
Angular requires.

## Actively supported versions

This table covers [Angular versions under active support](reference/releases#actively-supported-versions).

| Angular | Node.js                             | TypeScript     | RxJS               |
| ------- | ----------------------------------- | -------------- | ------------------ |
| 22.x.x  | ^22.22.3 \|\| ^24.15.0 \|\| ^26.0.0 | >=6.0.0 <6.1.0 | ^6.5.3 \|\| ^7.4.0 |
| 21.x.x  | ^20.19.0 \|\| ^22.12.0 \|\| ^24.0.0 | >=5.9.0 <6.0.0 | ^6.5.3 \|\| ^7.4.0 |
~~~~~

## Browser support

(lines 73-91 of the source file)

~~~~~
## Browser support

Angular uses the ["widely available" Baseline](https://web.dev/baseline) to define browser
support. For each major version, Angular supports browsers included in the Baseline of a
chosen date near the release date for that major.

The "widely available" Baseline includes browsers released less than 30 months (2.5 years)
of the chosen date within Baseline's core browser set (Chrome, Edge, Firefox, Safari) and
targets supporting approximately 95% of web users.

| Angular | Baseline Date | Browser Set                 |
| ------- | ------------- | --------------------------- |
| v22     | 2026-05-07    | [Browser Set][browsers-v22] |
| v21     | 2025-10-20    | [Browser Set][browsers-v21] |
| v20     | 2025-04-30    | [Browser Set][browsers-v20] |

[browsers-v22]: https://web-platform-dx.github.io/supported-browsers/?widelyAvailableOnDate=2026-05-07&includeDownstream=false
[browsers-v21]: https://web-platform-dx.github.io/supported-browsers/?widelyAvailableOnDate=2025-10-20&includeDownstream=false
[browsers-v20]: https://web-platform-dx.github.io/supported-browsers/?widelyAvailableOnDate=2025-04-30&includeDownstream=false
~~~~~
