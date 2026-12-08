---
source: https://github.com/nodejs/Release/blob/main/README.md
date: 2026-12-08
---

# Node.js release schedule (LTS lines)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Release schedule and phases

(lines 1-45 of the source file)

~~~~~
# Node.js Release Working Group

## Release schedule

| Release  | Status              | Codename     |Initial Release | Active LTS Start | Maintenance Start | End-of-life               |
| :--:     | :---:               | :---:        | :---:          | :---:            | :---:             | :---:                     |
| [22.x][] | **Maintenance LTS** | [Jod][]      | 2024-04-24     | 2024-10-29       | 2025-10-21        | 2027-04-30                |
| [24.x][] | **Maintenance LTS** | [Krypton][]  | 2025-05-06     | 2025-10-28       | 2026-10-20        | 2028-04-30                |
| [26.x][] | **Active LTS**      | [Lithium][]  | 2026-05-05     | 2026-10-28       | 2027-10-20        | 2029-04-30                |

| Release  | Status      | Codename     | Alpha Start | Current Start | LTS Start  | End-of-life |
| :--:     | :---:       | :---:        | :---:       | :---:         | :---:      | :---:       |
| 27.x     | **Alpha**   |              | 2026-10-28  | 2027-04-22    | 2027-10-20 | 2030-04-30  |

Dates are subject to change.

<p><img src="schedule.svg" alt="LTS Schedule"/></p>

The Release schedule is available also as a [JSON][] file.

### Release Phases

There are four phases that a Node.js release can be in: 'Alpha', 'Current',
'Active Long Term Support (LTS)', and 'Maintenance'. Starting with Node.js 27,
every release line goes through the 'Alpha' phase before its first 'Current'
release, and every release line is promoted to LTS. Those release lines stay in
'Active LTS' for the whole 30 months of Long Term Support and do not go through
the 'Maintenance' phase. See the
[Evolving the Node.js Release Schedule][] announcement for details.

Release lines up to and including Node.js 26 follow the previous schedule: they
do not go through the 'Alpha' phase, and odd-numbered release lines were not
promoted to LTS - they did not go through the 'Active LTS' or 'Maintenance'
phases.

 * Alpha - Should incorporate most of the changes that land on `nodejs/node`
 main branch, including *semver-major* (breaking) changes. Alpha releases (for
 example, `27.0.0-alpha.0.0.0`) are signed, tagged, and tested through
 [CITGM][], but their API and ABI may change between releases. They are intended
 for library authors and CI pipelines, not for production use.
 * Current - Should incorporate most of the non-major (non-breaking)
 changes that land on `nodejs/node` main branch.
 * Active LTS - New features, bug fixes, and updates that have been audited by
 the Release team and have been determined to be appropriate and stable for the
 release line.
~~~~~
