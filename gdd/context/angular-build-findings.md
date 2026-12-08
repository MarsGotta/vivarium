---
source: Research synthesis written for this repository from the dated tool-ng-*.md and tool-*.md copies in gdd/context/
date: 2026-12-08
scope: fit of the decided UI stack (Angular 22 + Kimen web components + TipTap core, inside Tauri 2.13 on macOS) with the build, test and gate toolchain in toolchain-findings.md
---

# Angular build and gate findings

How to read this file:

- **[S: file]** means the statement comes from the saved, dated source `gdd/context/<file>`.
- **[P]** means it is my proposal or inference. Nothing was installed and nothing was run against the project.
- **[U]** means uncertain: it needs a trial before a gate is sealed on it.

Pins that are not repeated here (TypeScript 6.0.3, Node 26.14.0, pnpm 12.26.0, ESLint 10.16.0, typescript-eslint 8.75.0, dependency-cruiser 18.9.0, Vitest 5.1.2 with Playwright WebKit, StrykerJS 10.1.1, WebdriverIO 9.33.1 with `@wdio/tauri-service` 1.5.1) come from `toolchain-findings.md`, section 1.

**Scope change, 2026-12-08:** Lit was dropped by the product owner. Question 2 (Lit decorators inside the Angular build, `ui/elements/` as a Lit project, Lit testing) is **not applicable: Lit dropped 2026-12-08**. The UI is Angular 22 + Kimen (`@kimen/elements` 0.10.0, optional `@kimen/angular`) + TipTap core. No Lit source was saved.

## 1. Verdict

**It fits, with three changes and one hole.**

- **Versions fit.** Angular 22.x requires TypeScript `>=6.0.0 <6.1.0` and Node `^22.22.3 || ^24.15.0 || ^26.0.0` [S: tool-ng-versions.md]. The packages declare `node: ^22.22.3 || ^24.15.0 || >=26.0.0` [S: tool-ng-registry.md]. `@angular/build` 22.3.0 declares the peers `typescript: >=6.0 <6.1` and `vitest: ^4.0.8 || ^5.0.0` [S: tool-ng-registry.md]. So TS 6.0.3, Node 26.14.0 and Vitest 5.1.2 all fit. The TS 6.0 pin in toolchain-findings is now required by Angular too, not only by typescript-eslint.
- **Change 1, types:** the UI type gate must run the Angular compiler (`ngc`), not plain `tsc`. Only the Angular compiler checks templates [P]. See section 4.
- **Change 2, lint:** add angular-eslint 22.8.0. It declares ESLint `^9 || ^10` and typescript-eslint `^8` [S: tool-ng-registry.md].
- **Change 3, Angular tests:** component tests that need the Angular compiler cannot be called as `vitest run --config …`.
  - The official route is `ng test` through `@angular/build:unit-test`. The builder creates Vitest itself and removes `test.projects` and `test.include` from any config you give it [S: tool-ng-testing-guide.md, tool-ng-unit-test-vitest-source.md].
  - The only way to call Vitest directly is the community Analog plugin [S: tool-ng-analog-vitest.md].
  - Plain Vitest still serves everything that does not import Angular, such as pure TS rules and TipTap extensions [P].
- **The hole: mutation.** StrykerJS cannot run through the Angular CLI's Vitest builder. Stryker maintainers say the CLI "fully encapsulates Vitest creation and configuration" [S: tool-ng-stryker-issues-angular-vitest.md]. The Angular CLI feature request for a programmatic API is open and "under consideration" [S: tool-ng-cli-issues-vitest.md]. Mutation is realistic only for pure TS modules tested by a plain Vitest node project [P].
- **Start gate:** it keeps its shape. It needs an explicit `ng build` step, and it must not depend on `beforeBuildCommand` (section 4) [P].

## 2. What changes in the toolchain table

| Row in toolchain-findings.md §1 | Change | Basis |
|---|---|---|
| TypeScript 6.0.3 | Unchanged pin. The UI gate runs `ngc` from `@angular/compiler-cli` 22.3.2 (peer `typescript >=6.0 <6.1`). `tsc` stays only for non-Angular TS such as configs and WDIO specs. | [S: tool-ng-registry.md], [P] |
| ESLint / typescript-eslint | Add `angular-eslint` 22.8.0 (TS rules, template parser, template rules) | [S: tool-ng-registry.md, tool-ng-angular-eslint-changelog.md] |
| Vitest 5.1.2 | Split: plain Vitest for non-Angular code (node + WebKit). Angular TestBed specs go through `ng test` (`@angular/build:unit-test` 22.3.0, which auto-detects `@vitest/browser-playwright`). | [S: tool-ng-unit-test-vitest-source.md], [P] |
| StrykerJS 10.1.1 | Scope reduced to pure TS under the plain Vitest node project | [S: tool-ng-stryker-issues-angular-vitest.md], [P] |
| Vite 8.4.2 (recorded, not studied) | No app-level Vite config. `@angular/build` 22.3.0 pins its own `vite 8.3.8` for the dev server, which "currently cannot be directly configured". | [S: tool-ng-registry.md, tool-ng-build-output.md] |
| Lit 3.3.3 (recorded) | Drop | scope change 2026-12-08 |
| new | `@angular/cli` 22.3.0 (`ng`), `@angular/build` 22.3.0, `@angular/core` 22.3.2 | [S: tool-ng-registry.md] |
| new, optional | `@kimen/angular` 0.10.0 (exact pin, together with `@kimen/elements`/`@kimen/tokens` 0.10.0) | [S: tool-ng-kimen-angular-published.md] |
| Tauri / start gate | Add an explicit `ng build` step and override `build.beforeBuildCommand` in a gate-owned merge config. Re-check which WDIO plugins 1.5.1 needs (section 4.7). | [S: tool-ng-tauri-build-config.md, tool-ng-wdio-tauri-plugin-setup.md], [P] |

## 3. Tools, versions, compatibility (2026-12-08)

| Tool | Version (date) | License | Compatibility with the pins | Source |
|---|---|---|---|---|
| `@angular/core`, `@angular/compiler-cli` (`ngc`) | 22.3.2 (2026-12-01); next 22.4.0-next.0 | MIT | Node `>=26.0.0` branch, TS `>=6.0 <6.1`; zone.js optional peer | tool-ng-registry.md |
| `@angular/cli` (`ng`), `@angular/build` | 22.3.0 (2026-11-19) | MIT | peers `vitest ^4.0.8 \|\| ^5.0.0`, `typescript >=6.0 <6.1` | tool-ng-registry.md |
| Angular 22 support table | 22.x: Node `^22.22.3 \|\| ^24.15.0 \|\| ^26.0.0`, TS `>=6.0.0 <6.1.0`; browsers = Baseline "widely available" on 2026-05-07 | MIT | fits Node 26.14.0 and TS 6.0.3 | tool-ng-versions.md |
| angular-eslint (+ plugin, template plugin, template parser) | 22.8.0 (2026-11-18) | MIT | peers `eslint ^9.0.0 \|\| ^10.0.0`, `typescript-eslint ^8.0.0`, `typescript *`. ESLint 10 support since 21.3.0; 22.0.0 "update to Angular 22 + TS 6" | tool-ng-registry.md, tool-ng-angular-eslint-changelog.md |
| `@analogjs/vitest-angular`, `@analogjs/vite-plugin-angular` (optional, community) | 3.0.1 (2026-11-30) | MIT | peers `vitest ^4.0.7 \|\| ^5.0.0`, `@angular/build ^20 \|\| ^21 \|\| ^22` | tool-ng-registry.md, tool-ng-analog-vitest.md |
| `vitest-browser-angular` (optional, community) | 0.5.1 (2026-09-16) | MIT | peers `vitest ^2.1.0 \|\| ^3.0.0 \|\| ^4.0.0 \|\| ^5.0.0`, `@angular/core >=20.0.0 <23.0.0` | tool-ng-registry.md, tool-ng-vitest-browser-angular.md |
| `@kimen/angular` | 0.10.0 (2026-12-08T13:12Z); 12 releases since 2026-11-25 | Apache-2.0 | peers `@angular/core`/`@angular/forms ^22.0.0`, `rxjs ^7.8.0`; depends on `@kimen/elements` 0.10.0 exactly | tool-ng-kimen-angular-published.md |
| `zone.js` | 0.16.3 | MIT | not needed: zoneless is the default in v21+ | tool-ng-registry.md, tool-ng-zoneless.md |
| StrykerJS + vitest-runner | 10.1.1 | Apache-2.0 | no support for `@angular/build:unit-test`; plain Vitest configs only | tool-ng-stryker-angular-guide.md, tool-ng-stryker-issues-angular-vitest.md |
| Tauri CLI | 2.13.0 | Apache-2.0 OR MIT | no Angular guide in the docs; the official scaffolder has an Angular 22 template | tool-ng-tauri-frontend-docs.md, tool-ng-tauri-create-app-angular.md |

## 4. Findings by question

### 4.1 Angular 22, the application builder and Tauri

- **Current release:** `@angular/core` 22.3.2 and the CLI/build 22.3.0 [S: tool-ng-registry.md]. The ranges you saw on angular.dev are confirmed: TS `>=6.0.0 <6.1.0`, Node `^22.22.3 || ^24.15.0 || ^26.0.0` [S: tool-ng-versions.md].
- **Angular 22.0.0 breaking changes that matter here:**
  - TS < 6.0 is dropped.
  - Components without `changeDetection` are now OnPush.
  - `data-` prefixed attributes no longer bind inputs.
  - Elements matched by several selectors fail at compile time.
  [S: tool-ng-changelog-22.md]
- **Output:** `@angular/build:application` writes to `dist/<project>` by default. A client-rendered app is served from `dist/<project>/browser/` [S: tool-ng-build-output.md].
- **Dev server:** the dev server is Vite, "encapsulated within the Angular CLI `dev-server` builder and currently cannot be directly configured" [S: tool-ng-build-output.md].
- **Tauri docs:** they have **no Angular guide**. The frontend folder lists Leptos, Next.js, Nuxt, Qwik, SvelteKit, Trunk and Vite [S: tool-ng-tauri-frontend-docs.md]. The official `create-tauri-app` has an Angular template, updated to v22 on 2026-06-16:
  - `beforeDevCommand = <pm> start` (that is `ng serve`)
  - `beforeBuildCommand = <pm> build` (that is `ng build`)
  - `devUrl = http://localhost:1420`
  - `frontendDist = ../dist/<name>/browser`
  - `serve.options.port: 1420`
  [S: tool-ng-tauri-create-app-angular.md]
- **Vivarium paths:** with the workspace in `ui/`, this becomes `frontendDist: "../ui/dist/<project>/browser"` relative to `src-tauri/tauri.conf.json` [P].
- **WKWebView/macOS: deep links.** For embedded assets, Tauri tries `path`, then `path.html`, then `path/index.html`, then falls back to `index.html` [S: tool-ng-tauri-build-config.md]. So Angular's default path routing with `<base href="/">` survives a reload at a deep URL, and no hash routing is needed [P]. Angular says to prefer `<base href>` over `--deploy-url` [S: tool-ng-build-output.md].
- **WKWebView/macOS: browser target.** Angular 22 targets the Baseline "widely available" browser set of 2026-05-07 [S: tool-ng-versions.md]. WKWebView is the macOS system engine, so the oldest macOS Vivarium supports decides whether that engine is inside Angular's set [U: minimum macOS not decided; engine-to-version mapping not sourced here].
- **WKWebView/macOS: CSP.** At compile time Tauri adds hashes and nonces to the assets it bundles. Its own example CSP uses `style-src 'unsafe-inline' 'self'` [S: tool-ng-tauri-csp.md]. Angular adds component styles at runtime. Whether a strict `style-src` works without extra Angular nonce setup is untested [U].

### 4.2 Lit inside the Angular build

**Not applicable: Lit dropped 2026-12-08.** One fact from this question still matters for the stack: the Angular CLI 22.3.0 workspace `tsconfig.json` sets `experimentalDecorators: true`, `target: ES2022`, `module: preserve` and `isolatedModules: true` [S: tool-ng-cli-tsconfig-template.md].

### 4.3 Testing

- **Builder and WebKit.** The `@angular/build:unit-test` builder runs Vitest browser mode with any of `@vitest/browser-playwright`, `-webdriverio` or `-preview`, whichever is installed first in that order [S: tool-ng-unit-test-vitest-source.md].
  - Browser names are lowercased, and a `Headless` suffix is stripped into a headless flag. So `WebkitHeadless` becomes Playwright `webkit`, headless [S: same file].
  - Angular's migration guide lists Playwright "for Chromium, Firefox, and WebKit" [S: tool-ng-testing-guide.md]. A community README configures `"browsers": ["Chromium", "Firefox", "Webkit"]` with the builder [S: tool-ng-vitest-browser-angular.md].
  - With `CI` set, it runs headless and non-interactive [S: tool-ng-testing-guide.md].
  - Coverage on WebKit must use istanbul, because V8 coverage throws for non-Chromium browsers [S: tool-ng-unit-test-vitest-source.md].
  - WebKit through the builder was not run [U].
- **Calling Vitest directly (the GDD rule):** not possible with the official builder.
  - `ng test` builds the specs and creates Vitest itself.
  - `runnerConfig` (or `--runner-config`) loads a named Vitest config, but the builder deletes `test.projects` and `test.include` and overrides `reporters` and `watch` when those builder options are set. The Angular team "does not provide support for the contents of the configuration file" [S: tool-ng-testing-guide.md, tool-ng-unit-test-vitest-source.md].
  - `--changed` is deliberately unsupported: "Tests are executed from bundled output which prevents Vitest from determining the affected tests" [S: tool-ng-unit-test-vitest-source.md, runner-args.ts on main, not in 22.3.0]. Issue #32343 asking for it is open [S: tool-ng-cli-issues-vitest.md].
  - For selection, the builder's `include` accepts file paths, and it "includes the corresponding test file if one exists" [S: tool-ng-unit-test-schema.md]. So a tracked launcher can pass touched specs [P].
  - The builder also has `reporters` and `outputFile`, so the gate can write JUnit [S: tool-ng-unit-test-schema.md].
- **What direct Vitest needs:** `@analogjs/vite-plugin-angular` in a plain Vitest config, plus `@analogjs/vitest-angular`'s `setupTestBed()` (zoneless by default).
  - In tests it compiles components in JIT mode and skips type checking by default (`jit: true` in tests, `disableTypeChecking: true`) [S: tool-ng-analog-vitest.md].
  - Analog's own table says the Angular builder lacks "Vitest CLI" and "Module Mocking/Graph" [S: tool-ng-analog-vitest.md; this is Analog's claim].
  - It is community-supported, not Angular-team [S: same file].
- **Kimen and TipTap tests:**
  - Kimen elements are Stencil web components with Shadow DOM, so tests that render them belong in browser mode (toolchain-findings §5).
  - TipTap core and its extensions import no Angular. They can run in a plain Vitest WebKit project with no Angular compiler [P].
  - Angular components that host Kimen or the editor run through `ng test --browsers WebkitHeadless` [P].
- **Proposal [P]:** keep the plain Vitest node and browser projects from toolchain-findings for code that does not import `@angular/*`. Add one `ng test` gate for Angular TestBed specs, and record that gate as an exception to "call the runner with its config". Analog is the fallback if that exception is rejected.

### 4.4 StrykerJS with Angular

- **No support today.** Stryker's Angular guide covers Karma and Jest only [S: tool-ng-stryker-angular-guide.md]. Stryker issue #5655 ("Angular 21 support using vitest") is open [S: tool-ng-stryker-issues-angular-vitest.md].
- **The maintainers' workaround is not gate-grade.** They suggest `buildCommand: "ng test --dump-virtual-files --watch=false"` plus a hand-recreated Vitest config. A user reported that the example repo still found no tests [S: tool-ng-stryker-issues-angular-vitest.md].
- **Analog works for others.** A reporter in #5729 runs the Stryker vitest-runner on Angular code through the Analog `angular()` plugin with `related: false` [S: same file].
- **Browser Mode** is not supported by the Stryker vitest-runner at all (toolchain-findings §4).
- **What is realistic [P]:**
  - Mutate pure TS modules that import nothing from `@angular/*`: domain rules, mappers from engine DTOs to view models, command and event adapters behind small interfaces.
  - Test those modules in the plain Vitest node project.
  - Keep Angular services thin wrappers around them.
  - Do not mutate templates or components.
  - Revisit if Angular CLI #32182 lands [S: tool-ng-cli-issues-vitest.md].

### 4.5 Lint and boundaries

- **angular-eslint fits the pins.** Version 22.8.0 works with ESLint 10.16.0, typescript-eslint 8.75.0 and TS 6.0.3, on the peer ranges above. Version 22.0.0 dropped ESLint 8 and eslintrc [S: tool-ng-angular-eslint-changelog.md].
- **Flat config shape:**
  - `angular.configs.tsRecommended` with `processor: angular.createProcessor()` for `*.ts` (it extracts inline templates).
  - `templateRecommended` plus `templateAccessibility` for `*.html`.
  [S: tool-ng-angular-eslint-rules.md]
- **TS rules for the structure you want** [S: tool-ng-angular-eslint-rules.md]:
  - Recommended: `prefer-standalone`, `prefer-inject`, `prefer-on-push-component-change-detection` (in v22 it flags only opt-outs to `Eager`/`Default`).
  - Optional: `prefer-signals`, `prefer-signal-model`, `prefer-output-emitter-ref`, `component-selector` and `directive-selector` (selector prefixes), `pipe-prefix`, `no-uncalled-signals`, `computed-must-return`, `reactive-context-must-read-signal`, `use-component-view-encapsulation`, `prefer-service-decorator` (Angular 22 `@Service`).
- **Template rules** [S: tool-ng-angular-eslint-rules.md]:
  - `prefer-control-flow` (recommended).
  - `no-call-expression`, `no-any`, `no-non-null-assertion`, `button-has-type`, `no-positive-tabindex`, `require-switch-default`.
  - `cyclomatic-complexity` and `conditional-complexity`, both with a default max of 5.
  - The accessibility set: `alt-text`, `click-events-have-key-events`, `elements-content`, `interactive-supports-focus`, `label-has-associated-control`, `mouse-events-have-key-events`, `no-autofocus`, `no-distracting-elements`, `role-has-required-aria`, `table-scope`, `valid-aria`.
  - How the a11y rules treat `ki-*` custom elements (for example `(click)` on `ki-button`) was not checked [U].
- **Complexity and length:**
  - The core `complexity` and `max-lines-per-function` rules from toolchain-findings still apply to all TS, including component classes [P].
  - For templates, set `@angular-eslint/template/cyclomatic-complexity` explicitly in the gate config. The GDD recipe wants written values, not defaults [P].
  - `component-max-inline-declarations` caps inline template and style lines [S: tool-ng-angular-eslint-rules.md].
- **dependency-cruiser setup:**
  - Point `options.tsConfig.fileName` at the gate's tsconfig. Only `compilerOptions` are read [S: tool-ng-dependency-cruiser-rules.md].
  - Templates are not parsed, but standalone components must import what their templates use in TS (`imports: [...]`), and lazy routes use `import()`. So the TS graph is complete [P].
- **Rules to write [P]:**
  - Feature folders are entered only through `index.ts`.
  - No `@tauri-apps/plugin-fs` under `ui/`.
  - A single IPC adapter folder is the only importer of `@tauri-apps/api`.
  - If a framework-free folder survives the Lit decision (for example TipTap extensions), forbid `@angular/` there. Under pnpm, resolved paths go through `node_modules/.pnpm/…`, so match `(^|/)node_modules/(\.pnpm/[^/]+/node_modules/)?@angular/` [U: check the resolved path form in a trial].

### 4.6 `@kimen/angular` versus plain tags

- **Angular 22 support: yes.** `@kimen/angular` 0.10.0 peers `@angular/core` and `@angular/forms` `^22.0.0` and `rxjs ^7.8.0`. It depends on `@kimen/elements` 0.10.0 exactly [S: tool-ng-kimen-angular-published.md].
  - The tarball is partial-Ivy built with Angular `22.3.0`. It has 159 components, all `OnPush`, each importing `@kimen/elements/components/ki-*.js` [S: same file].
  - It adds ControlValueAccessors (`TextValueAccessor`, `BooleanValueAccessor`, `SelectValueAccessor`) [S: same file].
- **Maturity:**
  - The wrapper's own tests use happy-dom at accessor-class level: "Full-TestBed integration stays a documented follow-up" [S: tool-ng-kimen-angular-published.md, GitHub main].
  - The README's zoneless note says Stencil events "arrive outside any scheduler — in zoneless apps drive updates with signals or `markForCheck` in handlers" [S: same file].
  - The **local checkout is stale**: version `0.0.0`, `private: true`, files dated 2026-08-20. GitHub main and npm are at 0.10.0 [S: tool-ng-kimen-angular-local.md, tool-ng-kimen-angular-published.md].
- **Plain tags with `CUSTOM_ELEMENTS_SCHEMA` under `strictTemplates`:**
  - The schema allows any dash-case element and dash-case property [S: tool-ng-custom-elements-schema.md].
  - **Property bindings are not type-checked.** The compiler sets `checkTypeOfDomBindings: false` "even in full template type-checking mode" [S: tool-ng-template-typecheck.md, compiler.ts v22.3.2]. So `[variant]="42"` on a plain `ki-button` compiles [P inference].
  - **Events and `#refs` can still be typed.** Angular types DOM events by emitting `element.addEventListener(name, …)` on the element type for that tag [S: tool-ng-template-typecheck.md, events.ts]. `@kimen/elements` 0.10.0 declares a global `HTMLElementTagNameMap` with typed `addEventListener` overloads per element [S: tool-ng-kimen-elements-typings.md].
  - So `$event` and `#ref` on plain tags should get Kimen types once any `@kimen/elements/ki-*` type is in the program [P; U: not tried with the schema].
- **With the wrapper**, bindings target Angular `input()`s, so `strictInputTypes` applies ("Verifies that component/directive bindings are assignable to their `input()`s") [S: tool-ng-template-typecheck.md]. No schema is needed for `ki-*` tags [P].
- **Proposal [P]:** use the wrapper for its type-checked bindings and forms. Pin all three Kimen packages to the same exact version. Keep plain tags plus schema as the fallback if the wrapper lags an Angular minor or major. Angular 23 will need a new wrapper peer range.
- **pnpm release age:**
  - `minimumReleaseAge` defaults to 1440 minutes (1 day). It applies to all dependencies [S: tool-ng-pnpm-minimum-release-age.md].
  - With the **built-in** default, strict mode is off, so pnpm "falls back to a version that doesn't meet the `minimumReleaseAge` constraint". An exact pin on 0.10.0 would therefore install today [S: same file; P inference].
  - If the project **sets** `minimumReleaseAge` itself, strict mode turns on, and resolution fails until about 2026-12-09T13:19Z. `@kimen/elements` 0.10.0 was published 2026-12-08T13:18:31Z [S: same file, tool-registry-npm.md].
  - `minimumReleaseAgeExclude` accepts `'@kimen/*'` or exact entries such as `@kimen/elements@0.10.0` [S: same file].
  - This refines toolchain-findings §6 item 6. The docs are from pnpm.io main (2026-12-07); behavior on 12.26.0 is assumed, not checked [U].

### 4.7 The macOS start gate

- **Nothing in `@wdio/tauri-service` is Angular-specific.** Three Angular-related points change the gate:
- **(a) Built assets, not the dev server.** `tauri build` always adds the `tauri/custom-protocol` feature, including with `--debug` [S: tool-ng-tauri-build-config.md, rust.rs].
  - Codegen embeds `frontendDist` unless it is a dev build with `devUrl` set [S: same file, context.rs].
  - So the debug binary under test serves the finished `ng build` output, and `ng serve` must not be running [P].
  - `tauri build` runs `beforeBuildCommand` from `tauri.conf.json`. In the Angular template that is a package script (`<pm> build`) [S: tool-ng-tauri-create-app-angular.md], which is exactly the indirection the GDD rule avoids.
  - Proposal: the gate runs `ng build` itself, then calls `tauri build --config gdd/checks/tauri.start.json`. That file is a JSON merge patch that sets `build.beforeBuildCommand` to `null` [P; the CLI merges `--config` values with `json_patch::merge` S: tool-ng-tauri-build-config.md; whether `null` removes the hook was not tried, U].
- **(b) WDIO plugins.** The 1.5.1 plugin-setup page calls `tauri-plugin-wdio` "**required**", and says the service "explicitly checks for the plugin and will fail if it's not available". It also needs `app.withGlobalTauri: true` and `import '@wdio/tauri-plugin'` in the frontend entry. Yet the same page says basic WebDriver operations work without it [S: tool-ng-wdio-tauri-plugin-setup.md].
  - toolchain-findings §2 listed only `tauri-plugin-wdio-webdriver` [U: trial whether a session starts without it].
  - If it is needed, the import goes in Angular's `main.ts`. Keep it out of shipped bundles with a dedicated Angular build configuration using `fileReplacements` [S: tool-ng-build-output.md; P]. `withGlobalTauri` can go in the gate's merge config only [P].
- **(c) Rendering is asynchronous.** Zoneless Angular renders after signal updates, template listeners, `markForCheck` and similar [S: tool-ng-zoneless.md], and components are OnPush by default [S: tool-ng-changelog-22.md].
  - The spec must wait for the engine-read value to appear (`waitUntil`) rather than read once [P].
  - Product code must put IPC results into signals, or the screen will not update [P].

## 5. Proposed gate command forms for the UI [P]

Run from the repository root. Commands that need the Angular workspace run with `ui/` as the working directory, because `ng` looks for `angular.json` there [U: lookup rule not sourced]. `<p>` is the Angular project name.

| Gate | Rung | Command | Notes |
|---|---|---|---|
| UI types incl. templates | form | `pnpm exec ngc -p gdd/checks/tsconfig.ng.json` | The gate tsconfig sets `noEmit: true` and `angularCompilerOptions` `strictTemplates`, `strictInjectionParameters`, `strictInputAccessModifiers`, `typeCheckHostBindings` (the last as in the Tauri template) [S: tool-ng-tauri-create-app-angular.md]. Analog documents `ngc -p tsconfig.app.json --noEmit` for type safety [S: tool-ng-analog-vitest.md]. Try it on Angular 22 [U]. |
| UI lint | form | `pnpm exec eslint --config gdd/checks/eslint.config.js --max-warnings 0 ui/src` | Core `complexity` 10 and `max-lines-per-function` 50 (toolchain-findings), angular-eslint recommended + accessibility, template `cyclomatic-complexity` written explicitly. `parserOptions.project` names the gate tsconfig. |
| UI boundaries | form | `pnpm exec depcruise --config gdd/checks/dependency-cruiser.cjs --output-type err ui/src` | `options.tsConfig.fileName: "gdd/checks/tsconfig.ng.json"`; rules as in 4.5 |
| Pure TS | piece | `pnpm exec vitest run --config gdd/checks/vitest.node.config.ts --reporter=default --reporter=junit --outputFile.junit=vitest-node-junit.xml` | Only files that import no `@angular/*`. `related`/`--changed` work here (toolchain-findings §3). |
| Framework-free browser code (TipTap extensions, direct Kimen element checks) | piece/together | `pnpm exec vitest run --config gdd/checks/vitest.browser.config.ts --reporter=default --reporter=junit --outputFile.junit=vitest-browser-junit.xml` | Playwright `webkit` instance, as in toolchain-findings |
| Angular components with Kimen/TipTap in WebKit | together | `pnpm exec ng test <p> --runner-config ../gdd/checks/vitest.ng.config.mts --browsers WebkitHeadless --no-watch --reporters default --reporters junit --output-file ng-junit.xml` (touched specs: add `--include <spec>` per file) | Official builder. `angular.json` and the build target it points at are product config, so list `ui/angular.json` among the gate's sealed files or accept the gap. The config's `test.projects`/`test.include` are ignored [S]. Repeated array flags and relative paths not tried [U]. Fallback: `pnpm exec vitest run --config gdd/checks/vitest.ng.config.ts` with the Analog plugin (community). |
| Mutation | piece | `pnpm exec stryker run gdd/checks/stryker.config.json --testFiles '<touched>'`, `run_whole` without `--testFiles` | vitest-runner with `vitest.configFile: gdd/checks/vitest.node.config.ts`; `mutate` limited to pure TS globs. Not for Angular components [S: 4.4]. |
| Start | whole | `pnpm exec ng build <p> --configuration <gate-config>` → `pnpm exec tauri build --debug --no-bundle --config gdd/checks/tauri.start.json` → `pnpm exec wdio run gdd/checks/wdio.start.conf.ts` | `--no-bundle` and `--config` exist in tauri-cli 2.13.0 [S: tool-ng-tauri-build-config.md]. The merge config clears `beforeBuildCommand` (4.7a). Use the production Angular configuration unless the WDIO frontend import forces a separate one (4.7b). |

## 6. Blockers and uncertainties

1. **Mutation of Angular code is blocked** until Angular CLI exposes Vitest (#32182, open) or the team adopts the Analog plugin [S: tool-ng-cli-issues-vitest.md, tool-ng-stryker-issues-angular-vitest.md]. The workaround is mutation of pure TS only [P].
2. **GDD rule tension.**
   - `ng test` and `ng build` read `angular.json`, which is product config. `--runner-config` can name a gate file, but the builder overrides parts of it [S: tool-ng-unit-test-vitest-source.md].
   - Decide between sealing `ui/angular.json` for those gates and using the community Analog route [P].
3. **No `--changed`/`related` for `ng test`** [S: tool-ng-unit-test-vitest-source.md]. Selection is per file through `include` [S: tool-ng-unit-test-schema.md], or through the `affected` map [P].
4. **`ngc` as a no-emit type gate** has only a third-party source [S: tool-ng-analog-vitest.md] [U].
5. **WebKit through the builder** is plausible from the code but was not run. Coverage there requires istanbul [S: tool-ng-unit-test-vitest-source.md] [U].
6. **WDIO plugins:** whether 1.5.1 needs `tauri-plugin-wdio`, `withGlobalTauri` and a frontend import for a plain session [S: tool-ng-wdio-tauri-plugin-setup.md] [U].
7. **`beforeBuildCommand: null`** in a merge patch: removal semantics not tried [U].
8. **CSP:** a strict `style-src` with Angular's runtime component styles [S: tool-ng-tauri-csp.md] [U].
9. **Minimum macOS** versus Angular 22's browser Baseline (2026-05-07) [S: tool-ng-versions.md] [U].
10. **Kimen pre-1.0 churn:** 12 `@kimen/angular` releases in 14 days. The wrapper has no TestBed tests, and the local checkout is stale [S: tool-ng-kimen-angular-published.md, tool-ng-kimen-angular-local.md]. Typed events on plain tags under the schema were not tried [U].
11. **pnpm strictness:** the built-in `minimumReleaseAge` is non-strict, and an explicit setting makes it strict. The docs are from main [S: tool-ng-pnpm-minimum-release-age.md] [U for 12.26.0].
12. **Two Vite copies:** `@angular/build` pins `vite 8.3.8`, while plain Vitest uses the project's Vite (8.4.2 latest). The effect of both in one lockfile is unknown [S: tool-ng-registry.md, tool-registry-npm.md] [U].
13. **angular-eslint accessibility rules on `ki-*` elements** not checked [U].

## 7. Sources and access notes

- **How sources were fetched:**
  - All `tool-ng-*.md` files were fetched on 2026-12-08: raw files from maintainer repositories at named tags or branches, the npm registry API, the GitHub REST API (authenticated `gh`), or two npm tarballs unpacked in a scratch folder.
  - The local Kimen checkout was read without running git.
- **Context7:**
  - `/websites/angular_dev` returned the same `runnerConfig` and `browsers` text as the saved guide.
  - `/tauri-apps/tauri-docs` returned only Vite and Next.js snippets for an Angular query, which is consistent with "no Angular guide".
  - Lit docs were read before the scope change and are not saved.
- **Version mismatches between tags and main:**
  - angular.dev pages were read as raw adev markdown. The versions table was taken from `main` (commit 2026-12-02). The v22.3.2 tag still lists v20 as supported.
  - `runnerArgs` and its unsupported-options list exist on angular-cli `main` (2026-11-16), not in v22.3.0.
- **Not opened or not usable:**
  - Tauri's CLI reference page is generated at build time (the `_cli.mdx` source holds no option list), so CLI options were read from `tauri-cli` source instead.
  - The Tauri CSP page is `csp.mdx`; the `.md` URL returns 404.
- **Not consulted:** the `software-rag` server, because this is tool and version research.
