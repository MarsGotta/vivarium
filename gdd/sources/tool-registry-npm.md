---
source: https://registry.npmjs.org/
date: 2026-12-08
---

# npm registry snapshot (frontend, test and E2E packages)

Retrieved 2026-12-08 by npm registry API (one GET per package); values copied as returned. Excerpts below are verbatim; only the headings and the line references are added.

## Per package: GET https://registry.npmjs.org/<name> (latest version unless stated)

~~~~~
package: pnpm
  dist-tags: {"latest-1": "1.43.1", "latest-2": "2.25.7", "latest-3": "3.8.1", "latest-4": "4.14.4", "latest-5": "5.18.10", "dev": "6.23.7-202112041634", "pr4475": "0.0.0-pr4475.1", "next-6": "6.35.1", "latest-6": "6.35.1", "latest-7": "7.33.5", "next-7": "7.33.7", "latest-8": "8.15.9", "next-8": "8.15.9", "next-9": "9.15.9", "latest-9": "9.15.9", "next-10": "10.34.9", "latest-10": "10.34.9", "latest-11": "11.29.0", "next-11": "11.29.0", "latest-12": "12.26.0", "latest": "12.26.0", "next-12": "12.28.0"}
  latest: 12.26.0  published: 2026-12-02T00:39:58.908Z
  license: MIT
  engines: {"node": ">=18"}
  11.0.0 published: 2026-04-28T09:34:08.502Z
  12.0.0 published: 2026-08-26T15:12:06.912Z

package: npm
  dist-tags: {"latest-1": "1.4.29", "latest-3": "3.10.10", "next-3": "3.10.10", "next-2": "2.15.12", "latest-2": "2.15.12", "next-4": "4.6.1", "latest-4": "4.6.1", "next-5": "5.10.0", "latest-5": "5.10.0", "next-7": "7.24.2", "latest-7": "7.24.2", "next-6": "6.14.18", "latest-6": "6.14.18", "v6.14-next": "6.14.18", "next-8": "8.19.4", "next-9": "9.9.4", "latest": "12.2.3", "next-10": "10.9.11", "next-11": "11.21.3", "next-12": "12.2.3"}
  latest: 12.2.3  published: 2026-11-18T00:32:29.486Z
  license: Artistic-2.0
  engines: {"node": "^22.22.2 || ^24.15.0 || >=26.0.0"}

package: typescript
  dist-tags: {"dev": "3.9.4", "tag-for-publishing-older-releases": "4.1.6", "insiders": "4.6.2-insiders.20220225", "latest": "7.0.2", "beta": "7.1.0-beta", "rc": "7.1.1-rc", "next": "7.2.0-dev.20261208.1"}
  latest: 7.0.2  published: 2026-07-08T15:55:18.431Z
  license: Apache-2.0
  engines: {"node": ">=16.20.0"}
  bin: {"tsc": "bin/tsc"}
  6.0.3 published: 2026-04-16T23:38:27.905Z
  7.0.2 published: 2026-07-08T15:55:18.431Z

package: eslint
  dist-tags: {"es6jsx": "0.11.0-alpha.0", "next": "10.0.0-rc.2", "maintenance": "9.39.5", "latest": "10.16.0"}
  latest: 10.16.0  published: 2026-11-27T16:23:21.440Z
  license: MIT
  engines: {"node": "^20.19.0 || ^22.13.0 || >=24"}

package: @eslint/js
  dist-tags: {"next": "10.0.0-rc.0", "latest": "10.0.1", "maintenance": "9.39.5"}
  latest: 10.0.1  published: 2026-02-06T22:34:56.290Z
  license: MIT
  engines: {"node": "^20.19.0 || ^22.13.0 || >=24"}

package: typescript-eslint
  dist-tags: {"rc-v8": "8.0.0-alpha.62", "latest": "8.75.0", "canary": "8.75.1-alpha.9"}
  latest: 8.75.0  published: 2026-12-07T17:06:21.725Z
  license: MIT
  engines: {"node": "^18.18.0 || ^20.9.0 || >=21.1.0"}
  peerDependencies: {"eslint": "^8.57.0 || ^9.0.0 || ^10.0.0", "typescript": ">=4.8.4 <6.1.0"}

package: @typescript-eslint/typescript-estree
  dist-tags: {"rc-v3": "3.0.0-alpha.27", "rc-v4": "4.0.0-alpha.16", "rc-v5": "5.0.0-alpha.42", "rc-v": "6.0.0-alpha.58", "rc-v6": "7.0.0-alpha.0", "rc-v8": "8.0.0-alpha.62", "latest": "8.75.0", "canary": "8.75.1-alpha.9"}
  latest: 8.75.0  published: 2026-12-07T17:09:34.669Z
  license: MIT
  engines: {"node": "^18.18.0 || ^20.9.0 || >=21.1.0"}
  peerDependencies: {"typescript": ">=4.8.4 <6.1.0", "@typescript/native": "npm:typescript@>=7.1.0-dev.20261009.1 || >=7.1.0-beta <7.1.0-dev"}
  peerDependenciesMeta: {"@typescript/native": {"optional": true}}

package: dependency-cruiser
  dist-tags: {"version-10": "10.9.0", "beta": "18.8.0-beta-2", "latest": "18.9.0"}
  latest: 18.9.0  published: 2026-11-22T18:02:21.890Z
  license: MIT
  engines: {"node": "^22||^24||>=26"}
  supportedTranspilers: {"swc": ">=1.0.0 <2.0.0", "babel": ">=7.0.0 <9.0.0", "svelte": ">=3.0.0 <6.0.0", "livescript": ">=1.0.0 <2.0.0", "typescript": ">=2.0.0 <7.0.0||>=7.1.0 <8.0.0", "coffeescript": ">=1.0.0 <3.0.0", "coffee-script": ">=1.0.0 <2.0.0", "@vue/compiler-sfc": ">=3.0.0 <4.0.0", "vue-template-compiler": ">=2.0.0 <3.0.0"}

package: eslint-plugin-boundaries
  dist-tags: {"beta": "7.0.0-beta.2", "latest": "7.4.5"}
  latest: 7.4.5  published: 2026-11-25T14:13:25.465Z
  license: MIT
  engines: {"node": ">=18.18"}

package: vitest
  dist-tags: {"V3": "3.2.7", "rc": "5.0.0-rc.4", "V4": "4.1.12", "beta": "5.2.0-beta.1", "latest": "5.1.2"}
  latest: 5.1.2  published: 2026-11-25T11:52:10.118Z
  license: MIT
  engines: {"node": "^22.12.0 || ^24.0.0 || >=26.0.0"}
  peerDependencies: {"vite": "^6.4.0 || ^7.0.0 || ^8.0.0", "jsdom": "*", "happy-dom": "*", "@vitest/ui": "5.1.2", "@types/node": "^22.0.0 || >=24.0.0", "@edge-runtime/vm": "*", "@opentelemetry/api": "^1.9.0", "@vitest/coverage-v8": "5.1.2", "@vitest/browser-preview": "5.1.2", "@vitest/coverage-istanbul": "5.1.2", "@vitest/browser-playwright": "5.1.2", "@vitest/browser-webdriverio": "^5.0.0-beta.5 || >=5.0.0"}

package: @vitest/browser
  dist-tags: {"V3": "3.2.7", "rc": "5.0.0-rc.4", "V4": "4.1.12", "beta": "5.2.0-beta.1", "latest": "5.1.2"}
  latest: 5.1.2  published: 2026-11-25T11:50:56.523Z
  license: MIT
  engines: null

package: @vitest/browser-playwright
  dist-tags: {"rc": "5.0.0-rc.4", "V4": "4.1.12", "beta": "5.2.0-beta.1", "latest": "5.1.2"}
  latest: 5.1.2  published: 2026-11-25T11:50:56.170Z
  license: MIT
  engines: null
  peerDependencies: {"vitest": "5.1.2", "playwright": "*"}

package: @vitest/browser-webdriverio
  dist-tags: {"beta": "5.0.0-beta.6", "rc": "5.0.0-rc.1", "latest": "5.0.0", "V4": "4.1.12"}
  latest: 5.0.0  published: 2026-09-08T11:47:06.464Z
  license: MIT
  engines: {"node": "^22.12.0 || ^24.0.0 || >=26.0.0"}

package: jsdom
  dist-tags: {"latest": "31.0.1"}
  latest: 31.0.1  published: 2026-11-13T06:36:48.104Z
  license: MIT
  engines: {"node": "^22.22.2 || ^24.15.0 || >=26.0.0"}

package: happy-dom
  dist-tags: {"latest": "21.0.4"}
  latest: 21.0.4  published: 2026-10-20T18:05:53.295Z
  license: MIT
  engines: {"node": ">=20.0.0"}

package: @stryker-mutator/core
  dist-tags: {"next": "6.4.0-beta.3", "latest": "10.1.1"}
  latest: 10.1.1  published: 2026-10-23T19:18:22.458Z
  license: Apache-2.0
  engines: {"node": ">=22.0.0"}

package: @stryker-mutator/vitest-runner
  dist-tags: {"latest": "10.1.1"}
  latest: 10.1.1  published: 2026-10-23T19:18:49.904Z
  license: Apache-2.0
  engines: {"node": ">=22.0.0"}
  peerDependencies: {"vitest": ">=2.0.0", "@stryker-mutator/core": "10.1.1"}

package: @stryker-mutator/typescript-checker
  dist-tags: {"next": "6.4.0-beta.3", "latest": "10.1.1"}
  latest: 10.1.1  published: 2026-10-23T19:18:45.323Z
  license: Apache-2.0
  engines: {"node": ">=22.0.0"}

package: @tauri-apps/api
  dist-tags: {"next": "3.0.0-alpha.3", "latest": "2.13.0"}
  latest: 2.13.0  published: 2026-11-28T11:50:51.917Z
  license: Apache-2.0 OR MIT
  engines: null
  description: Tauri API definitions

package: @tauri-apps/cli
  dist-tags: {"next": "3.0.0-alpha.6", "latest": "2.13.0"}
  latest: 2.13.0  published: 2026-11-28T15:00:48.141Z
  license: Apache-2.0 OR MIT
  engines: {"node": ">= 10"}

package: @wdio/cli
  dist-tags: {"latest-5": "5.23.0", "beta": "7.0.0-beta.4", "v7": "7.40.0", "v8": "8.46.0", "latest": "10.2.0", "next": "10.2.0-alpha.100.sha-b38abd894", "v9": "9.33.1"}
  latest: 10.2.0  published: 2026-11-06T02:04:15.696Z
  license: MIT
  engines: {"node": ">=22.23.4 <23 || >=24.22.1 <25 || >=26.12.1"}
  v9 (9.33.1) published: 2026-11-03T00:02:34.883Z  engines: {"node": ">=18.20.8 <19 || >=20.20.2 <21 || >=22.23.4 <23 || >=24.22.1 <25 || >=26.12.1"}

package: webdriverio
  dist-tags: {"alpha": "5.0.0-alpha.14", "latest-5": "5.23.0", "beta": "7.0.0-beta.4", "v7": "7.40.0", "v8": "8.46.0", "latest": "10.2.0", "next": "10.2.0-alpha.100.sha-b38abd894", "v9": "9.33.1"}
  latest: 10.2.0  published: 2026-11-06T02:04:31.018Z
  license: MIT
  engines: {"node": ">=22.23.4 <23 || >=24.22.1 <25 || >=26.12.1"}

package: @wdio/tauri-service
  dist-tags: {"latest": "1.5.1", "next": "2.0.0-next.1"}
  latest: 1.5.1  published: 2026-10-24T14:52:13.317Z
  license: MIT
  engines: {"node": ">=18.20.0"}
  peerDependencies: {"webdriverio": "^9.0.0"}

package: @crabnebula/tauri-driver
  dist-tags: {"latest": "2.0.9"}
  latest: 2.0.9  published: 2026-02-12T12:01:56.338Z
  license: MIT
  engines: {"node": ">= 10"}

package: @kimen/elements
  dist-tags: {"bootstrap": "0.0.0", "latest": "0.10.0"}
  latest: 0.10.0  published: 2026-12-08T13:18:31.318Z
  license: Apache-2.0
  engines: null

package: @kimen/tokens
  dist-tags: {"bootstrap": "0.0.0", "latest": "0.10.0"}
  latest: 0.10.0  published: 2026-12-08T13:11:07.819Z
  license: Apache-2.0
  engines: null

package: @kimen/react
  dist-tags: {"bootstrap": "0.0.0", "latest": "0.10.0"}
  latest: 0.10.0  published: 2026-12-08T13:10:49.871Z
  license: Apache-2.0
  engines: null
  peerDependencies: {"react": "^18 || ^19", "react-dom": "^18 || ^19"}

package: @tiptap/core
  dist-tags: {"pre": "2.7.0-pre.0", "next": "3.0.0-beta.14", "beta": "3.0.2-beta.0", "v2-latest": "2.27.3", "latest": "3.35.2"}
  latest: 3.35.2  published: 2026-12-07T07:58:27.870Z
  license: MIT
  engines: null

package: @tiptap/pm
  dist-tags: {"pre": "2.7.0-pre.0", "next": "3.0.0-beta.14", "beta": "3.0.2-beta.0", "v2-latest": "2.27.3", "latest": "3.35.2"}
  latest: 3.35.2  published: 2026-12-07T07:58:23.956Z
  license: MIT
  engines: null

package: lit
  dist-tags: {"next": "2.3.0-next.1", "pre": "3.0.0-pre.1", "latest": "3.3.3"}
  latest: 3.3.3  published: 2026-05-14T03:55:58.007Z
  license: BSD-3-Clause
  engines: null

package: react
  dist-tags: {"beta": "19.0.0-beta-26f2496093-20240514", "rc": "19.0.0-rc.1", "next": "19.3.0-canary-d5736f09-20260507", "latest": "19.3.1", "backport": "19.1.10", "experimental": "0.0.0-experimental-ec57b8ff-20261207", "canary": "19.3.0-canary-ec57b8ff-20261207"}
  latest: 19.3.1  published: 2026-10-14T16:47:15.290Z
  license: MIT
  engines: {"node": ">=0.10.0"}

package: vite
  dist-tags: {"alpha": "6.0.0-alpha.24", "previous": "6.4.6", "beta": "8.4.0-beta.2", "latest": "8.4.2"}
  latest: 8.4.2  published: 2026-12-08T08:02:45.290Z
  license: MIT
  engines: {"node": "^20.19.0 || >=22.12.0"}

package: playwright
  dist-tags: {"rc": "1.18.0-rc1", "beta": "1.65.1-beta-1796146691000", "latest": "1.65.2", "next": "1.66.0-alpha-2026-12-06", "next-pending": "1.66.0-alpha-2026-12-08"}
  latest: 1.65.2  published: 2026-12-01T17:53:45.463Z
  license: Apache-2.0
  engines: {"node": ">=20"}

package: @testing-library/react
  dist-tags: {"beta": "11.0.0-beta.1", "release-12.x": "12.1.5", "alpha": "14.0.0-alpha.3", "release-14.x": "14.3.1", "latest": "16.3.3"}
  latest: 16.3.3  published: 2026-08-27T17:41:18.735Z
  license: MIT
  engines: {"node": ">=18"}
~~~~~

## Executables (bin field of the version named)

~~~~~
dependency-cruiser@18.9.0 bin: {"depcruise": "bin/dependency-cruiser.mjs", "depcruise-fmt": "bin/depcruise-fmt.mjs", "dependency-cruise": "bin/dependency-cruiser.mjs", "depcruise-baseline": "bin/depcruise-baseline.mjs", "dependency-cruiser": "bin/dependency-cruiser.mjs", "depcruise-wrap-stream-in-html": "bin/wrap-stream-in-html.mjs"}
@stryker-mutator/core@10.1.1 bin: {"stryker": "bin/stryker.js"}
vitest@5.1.2 bin: {"vitest": "./vitest.mjs"}
eslint@10.16.0 bin: {"eslint": "bin/eslint.js"}
@wdio/cli@9.33.1 bin: {"wdio": "bin/wdio.js"}
@tauri-apps/cli@2.13.0 bin: {"tauri": "tauri.js"}
typescript@7.0.2 bin: {"tsc": "bin/tsc"}
~~~~~
