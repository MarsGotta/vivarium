---
source: /Users/marsgotta/Projects/kimen/packages/angular (package.json, README.md, tsconfig.lib.json, vitest.config.ts; files last modified 2026-08-20) and /Users/marsgotta/Projects/kimen/packages/elements/docs/frameworks.mdx (2026-08-20)
date: 2026-12-08
---

# Kimen Angular wrapper: local checkout

Read 2026-12-08 from the local checkout (no git command was run). The local checkout is older than the published package: it says version 0.0.0 and private true, while npm and GitHub main show 0.10.0 (see tool-ng-kimen-angular-published.md). Excerpts are verbatim.

## package.json

(lines 1-63 of the source file)

~~~~~
{
  "name": "@kimen/angular",
  "version": "0.0.0",
  "private": true,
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
    "tslib": "^2.8.1"
  },
  "peerDependencies": {
    "@angular/core": "^22.0.0",
    "@angular/forms": "^22.0.0",
    "rxjs": "^7.8.0"
  },
  "devDependencies": {
    "@angular/common": "^22.0.0",
    "@angular/compiler": "^22.0.0",
    "@angular/compiler-cli": "^22.0.0",
    "@angular/core": "^22.0.0",
    "@angular/forms": "^22.0.0",
    "@angular/platform-browser": "^22.0.0",
    "@types/node": "26.1.2",
    "@vitest/browser-playwright": "4.1.10",
    "ng-packagr": "22.1.1",
    "playwright": "1.62.1",
    "rxjs": "7.8.2",
    "vitest": "4.1.10"
  },
  "nx": {
    "tags": [
      "scope:wrapper"
    ],
    "targets": {
      "build": {
        "dependsOn": [
          "^build"
        ],
        "inputs": [
          "{projectRoot}/**/*"
        ],
        "outputs": [
          "{projectRoot}/dist"
        ]
      },
      "test": {
        "dependsOn": [
          "build"
        ]
      }
    }
  }
}
~~~~~

## README.md

(lines 1-60 of the source file)

~~~~~
# @kimen/angular

Generated Angular bindings for the Kimen `ki-*` web components (spec 034):
every published component as a standalone, typed Angular component —
`ki-*` custom events bind natively by their DOM name
(`(ki-dismiss)="..."`), exactly once, with no output machinery — plus **ControlValueAccessor directives** wiring
the form components into template-driven and reactive forms over their
re-dispatched native `input`/`change` events.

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
- **Peers**: `@angular/core` and `@angular/forms` `^22` (the library ships
  partial-Ivy Angular Package Format built on Angular 22).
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
[`@kimen/tokens` README](../tokens/README.md).

~~~~~

## tsconfig.lib.json angularCompilerOptions

(lines 19-27 of the source file)

~~~~~
  },
  "angularCompilerOptions": {
    "compilationMode": "partial",
    "strictInjectionParameters": true,
    "strictInputAccessModifiers": true,
    "//": "strictTemplates stays off: the value-accessor host bindings are machine-generated ($event.target?.['value']) and typed against EventTarget; template type-checking a generated string binding adds no safety and rejects the official output-target shape.",
    "strictTemplates": false
  },
  "include": ["src/**/*.ts"]
~~~~~

## vitest.config.ts

(lines 1-20 of the source file)

~~~~~
import { join } from 'node:path';

import { defineConfig } from 'vitest/config';

const cacheRoot = process.env['KIMEN_CACHE_ROOT'];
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

## frameworks.mdx: Angular without the wrapper

(lines 164-203 of the source file)

~~~~~
## Angular

Add `CUSTOM_ELEMENTS_SCHEMA` so the compiler accepts non-Angular tags, bind
properties with `[...]` and events with `(...)` — Angular attaches them with
`addEventListener`, so `(change)` and `(ki-close)` both work as-is:

```ts
// main.ts — register once, at the entry point
import { defineCustomElement as defineKiSwitch } from '@kimen/elements/ki-switch';

defineKiSwitch();
```

```ts
// notifications.component.ts
import { Component, CUSTOM_ELEMENTS_SCHEMA } from '@angular/core';
import type { KiSwitch } from '@kimen/elements/ki-switch';

@Component({
  selector: 'app-notifications',
  standalone: true,
  schemas: [CUSTOM_ELEMENTS_SCHEMA],
  template: `
    <ki-switch [checked]="enabled" (change)="onChange($event)">Email notifications</ki-switch>
  `,
})
export class NotificationsComponent {
  enabled = true;

  onChange(event: Event): void {
    this.enabled = (event.target as KiSwitch).checked;
  }
}
```

Load the token stylesheet globally, for example via `angular.json`:

```json
"styles": ["src/styles.css", "node_modules/@kimen/tokens/dist/css/tokens.css"]
```
~~~~~
