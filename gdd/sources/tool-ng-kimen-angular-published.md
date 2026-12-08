---
source: https://registry.npmjs.org/@kimen/angular (0.10.0 tarball) and https://github.com/kimen-dev/kimen/blob/main/packages/angular/ (package.json, vitest.config.ts; last commit touching the folder 2b99f96739, 2026-12-08), /packages/elements/docs/frameworks.mdx
date: 2026-12-08
---

# @kimen/angular 0.10.0: published package and repository main

Retrieved 2026-12-08: registry metadata by API, the 0.10.0 tarball unpacked in a scratch folder and inspected with grep, GitHub files by raw download. Excerpts are verbatim; the grep counts are command output.

## Registry: versions and publish times

(lines 1-20 of the source file)

~~~~~
dist-tags: {"bootstrap": "0.0.0", "latest": "0.10.0"}
created 2026-11-25T09:33:01.796Z
modified 2026-12-08T13:12:32.039Z
0.0.0-stage 2026-11-25T09:33:01.796Z
0.0.0 2026-11-25T09:35:08.981Z
0.2.1 2026-11-25T11:36:11.813Z
0.3.0 2026-11-25T17:52:19.112Z
0.4.0 2026-11-26T13:11:02.366Z
0.5.0 2026-11-27T11:36:33.804Z
0.6.0 2026-11-27T12:42:50.980Z
0.7.1 2026-11-30T00:46:40.464Z
0.7.2 2026-11-30T21:03:29.487Z
0.8.0 2026-12-01T14:51:02.717Z
0.9.0 2026-12-02T12:23:34.243Z
0.10.0 2026-12-08T13:12:31.434Z

~~~~~

## Registry: 0.10.0 fields

(lines 1-20 of the source file)

~~~~~
version: "0.10.0"
license: "Apache-2.0"
peerDependencies: {"rxjs": "^7.8.0", "@angular/core": "^22.0.0", "@angular/forms": "^22.0.0"}
dependencies: {"tslib": "2.9.1", "@kimen/elements": "0.10.0"}
exports: {".": {"types": "./types/kimen-angular.d.ts", "default": "./fesm2022/kimen-angular.mjs"}, "./package.json": {"default": "./package.json"}}
sideEffects: false
module: "fesm2022/kimen-angular.mjs"
typings: "types/kimen-angular.d.ts"
repository: {"url": "git+https://github.com/kimen-dev/kimen.git", "type": "git", "directory": "packages/angular"}

~~~~~

## Registry: 0.10.0 README

(lines 1-200 of the source file)

~~~~~
# @kimen/angular

Generated Angular bindings for the Kimen `ki-*` web components (spec 034):
every published component as a standalone, typed Angular component —
`ki-*` custom events bind natively by their DOM name
(`(ki-dismiss)="..."`), exactly once, with no output machinery — plus **ControlValueAccessor directives** wiring
the form components into template-driven and reactive forms over their
re-dispatched native `input`/`change` events.

```sh
pnpm add @kimen/angular @kimen/tokens
# or: npm install @kimen/angular @kimen/tokens
```

`@kimen/angular` depends on `@kimen/elements` at its own version; install
`@kimen/tokens` at that same version and load its stylesheets once, for
example in the `styles` array of `angular.json`: the token core, one sheet
for every `ki-*` tag you render, and the page contract.

```json
"styles": [
  "node_modules/@kimen/tokens/dist/css/core.css",
  "node_modules/@kimen/tokens/dist/css/ki-button.css",
  "node_modules/@kimen/tokens/dist/css/ki-checkbox.css",
  "node_modules/@kimen/tokens/dist/css/ki-input.css",
  "node_modules/@kimen/tokens/dist/css/base.css",
  "src/styles.css"
]
```

The full `node_modules/@kimen/tokens/dist/css/tokens.css` replaces the core
and the tag sheets when the app uses most of the catalog.

```ts
import { Component } from '@angular/core';
import { ReactiveFormsModule, FormControl } from '@angular/forms';
import { KiButton, KiCheckbox, KiInput, BooleanValueAccessor, TextValueAccessor } from '@kimen/angular';

@Component({
  selector: 'app-settings',
  standalone: true,
  imports: [ReactiveFormsModule, KiButton, KiCheckbox, KiInput, BooleanValueAccessor, TextValueAccessor],
  template: `
    <ki-input label="Name" [formControl]="name"></ki-input>
    <ki-checkbox [formControl]="notify">Email notifications</ki-checkbox>
    <ki-button variant="primary" (click)="save()">Save</ki-button>
  `,
})
export class SettingsComponent {
  name = new FormControl('');
  notify = new FormControl(false, { nonNullable: true });
}
```

- **Typed events, no `@Output`**: `ki-*` events bind by native DOM name
  (`(ki-dismiss)="onDismiss($event)"`). Under `strictTemplates`, `$event`
  is fully typed (e.g. `KiAlertCustomEvent<null>`) with **no cast** — the
  type comes from the elements' `HTMLElementTagNameMap` and
  `addEventListener` overloads, not from an Angular output. The upstream
  `@stencil/angular-output-target` output shape for kebab-case events is
  broken (it throws at view creation, and a wired output double-fires under
  Ivy), so the generation pipeline removes the output machinery and the
  native path is the single, once-only event channel.
- **Value accessors**: `TextValueAccessor` (`ki-input`, `ki-textarea` —
  `value` on `input`), `BooleanValueAccessor` (`ki-checkbox`, `ki-switch`
  — `checked` on `change`), `SelectValueAccessor` (`ki-select`,
  `ki-radio-group` — `value` on `change`). Import them alongside the
  components they bind.
- **Peers**: `@angular/core` and `@angular/forms` `^22.0.0` and `rxjs`
  `^7.8.0` (the library ships partial-Ivy Angular Package Format built on
  Angular 22).
- **Zoneless note**: the generated components are OnPush; Stencil events
  arrive outside any scheduler — in zoneless apps drive updates with
  signals or `markForCheck` in handlers.
- **Client-side only**: SSR/DSD support is a deferred bet of the
  repository.
- Generated from the same source of truth as every other Kimen artifact
  and drift-gated in CI — never hand-edited (constitution Art. I).
  Importing a component's module registers exactly that element at
  import time; modules you never import tree-shake away.

Theming stays at the token layer: see the
[`@kimen/tokens` README](https://github.com/kimen-dev/kimen/blob/main/packages/tokens/README.md).


~~~~~

## Tarball inspection (grep counts over fesm2022/kimen-angular.mjs)

(lines 1-20 of the source file)

~~~~~
$ grep -o 'minVersion: *"[^"]*"' fesm2022/kimen-angular.mjs | sort | uniq -c
 326 minVersion: "12.0.0"
 163 minVersion: "14.0.0"
$ grep -o 'version: *"22[^"]*"' fesm2022/kimen-angular.mjs | sort | uniq -c
 489 version: "22.3.0"
$ grep -o 'changeDetection: [^,]*' fesm2022/kimen-angular.mjs | sort | uniq -c
 159 changeDetection: ChangeDetectionStrategy.OnPush
 159 changeDetection: i0.ChangeDetectionStrategy.OnPush
$ grep -o 'from "@kimen/elements[^"]*"' fesm2022/kimen-angular.mjs | wc -l
     159
$ grep -o 'from "@kimen/elements[^"]*"' fesm2022/kimen-angular.mjs | head -3
from "@kimen/elements/components/ki-accordion.js"
from "@kimen/elements/components/ki-ai-label.js"
from "@kimen/elements/components/ki-alert.js"

~~~~~

## GitHub main: packages/angular/package.json

(lines 1-45 of the source file)

~~~~~
{
  "name": "@kimen/angular",
  "version": "0.10.0",
  "private": false,
  "license": "Apache-2.0",
  "description": "Generated Angular bindings for the Kimen ki-* web components (spec 034): standalone typed components whose ki-* events bind natively by DOM event name ((ki-dismiss)=\"...\", typed under strict templates) and ControlValueAccessors wiring the form components to template-driven and reactive forms over their re-dispatched native events. Built as an Angular Package Format library; client-side rendering; generated from the same source of truth as every other Kimen artifact and never hand-edited.",
  "repository": {
    "type": "git",
    "url": "git+https://github.com/kimen-dev/kimen.git",
    "directory": "packages/angular"
  },
  "sideEffects": false,
  "scripts": {
    "build": "ng-packagr -p ng-package.json -c tsconfig.lib.json",
    "test": "vitest run"
  },
  "dependencies": {
    "@kimen/elements": "workspace:*",
    "tslib": "2.9.1"
  },
  "peerDependencies": {
    "@angular/core": "^22.0.0",
    "@angular/forms": "^22.0.0",
    "rxjs": "^7.8.0"
  },
  "devDependencies": {
    "@angular/common": "22.3.0",
    "@angular/compiler": "22.3.0",
    "@angular/compiler-cli": "22.3.0",
    "@angular/core": "22.3.0",
    "@angular/forms": "22.3.0",
    "@angular/platform-browser": "22.3.0",
    "@types/node": "26.6.11",
    "@vitest/browser-playwright": "5.1.2",
    "ng-packagr": "22.3.0",
    "playwright": "1.65.1",
    "rxjs": "7.8.2",
    "vitest": "5.1.2"
  },
  "nx": {
    "tags": [
      "scope:wrapper"
    ],
    "targets": {
      "build": {
~~~~~

## GitHub main: packages/angular/vitest.config.ts

(lines 1-20 of the source file)

~~~~~
import { join } from 'node:path';

import { defineConfig } from 'vitest/config';

const cacheRoot = process.env['KIMEN_WORKTREE_CACHE_ROOT'] ?? process.env['KIMEN_CACHE_ROOT'];
const cacheDir = cacheRoot ? join(cacheRoot, 'vite/angular-wrapper') : undefined;

// The Angular value-accessor scenario exercises the generated accessor
// CLASS against a real FormControl and a real DOM element (happy-dom
// suffices: no shadow DOM is involved — the accessor reads and writes host
// element properties and listens to the re-dispatched native events).
// Full-TestBed integration stays a documented follow-up (research D8).
export default defineConfig({
  ...(cacheDir ? { cacheDir } : {}),
  test: {
    name: 'angular-wrapper',
    environment: 'happy-dom',
    include: ['tests/**/*.spec.ts'],
  },
});
~~~~~
