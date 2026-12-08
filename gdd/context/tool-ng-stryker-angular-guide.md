---
source: "https://stryker-mutator.io/docs/stryker-js/guides/angular (raw: https://github.com/stryker-mutator/stryker-js/blob/master/docs/guides/angular.md, last commit 841941385d, 2026-10-09)"
date: 2026-12-08
---

# StrykerJS Angular guide (covers Karma and Jest only)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source at branch master. Excerpts below are verbatim; only the headings and the line references are added.

## Intro

(lines 1-9 of the source file)

~~~~~
---
title: Angular
custom_edit_url: https://github.com/stryker-mutator/stryker-js/edit/master/docs/guides/angular.md
---

StrykerJS supports Angular projects using the Angular CLI starting from @angular/cli v9.0.0. If you're using an older version, check the tips below.

Angular 16 introduced [experimental support for Jest](https://blog.angular.io/angular-v16-is-here-4d7a28ec680d#1048), which is also supported in StrykerJS.

~~~~~

## Angular with Karma (heading and note)

(lines 10-18 of the source file)

~~~~~
## Angular with Karma

:::note

This setup only works with @angular/cli 9.0.0 or higher. If you're using an older version, we highly recommend upgrading to at least version 9.0.0 of the CLI. Refer to the [Angular Update Guide](https://update.angular.io/) for assistance. If upgrading isn't feasible, see [the legacy guide for Stryker 3 and Angular CLI 6.1-8.2](./legacy/stryker-3/angular.md).

:::

Install the Stryker packages using the command `npm init stryker@latest`.
~~~~~

## Angular with experimental Jest support (note)

(lines 49-56 of the source file)

~~~~~
## Angular with experimental Jest support

:::note

Jest support in Angular is experimental, so the integration StrykerJS needs is not supported yet. Help improve this integration by up-voting [issue #25434 in the angular-cli issue tracker](https://github.com/angular/angular-cli/issues/25434). Below is a setup that currently works but may change in the future.

:::

~~~~~
