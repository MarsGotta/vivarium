---
source: https://registry.npmjs.org/
date: 2026-12-08
---

# npm registry snapshot: Angular, angular-eslint, Analog, Kimen Angular wrapper

Retrieved 2026-12-08 by npm registry API (one GET per package); values copied as returned by a script that prints dist-tags, latest version, publish time, license, engines, peer dependencies, dependencies (when fewer than 40) and bin. Only the headings are added.

## Per package (latest version)

(lines 1-116 of the source file)

~~~~~
package: @angular/core
  dist-tags: {"v4-lts": "4.4.7", "v5-lts": "5.2.11", "v6-lts": "6.1.10", "v7-lts": "7.2.15", "v8-lts": "8.2.14", "v9-lts": "9.1.13", "v10-lts": "10.2.5", "v11-lts": "11.2.14", "v12-lts": "12.2.17", "v14-lts": "14.3.0", "v13-lts": "13.4.0", "v15-lts": "15.2.10", "v16-lts": "16.2.12", "v17-lts": "17.3.12", "v18-lts": "18.2.14", "v19-lts": "19.2.25", "v20-lts": "20.3.36", "latest": "22.3.2", "next": "22.4.0-next.0", "v21-lts": "21.2.27"}
  latest: 22.3.2  published: 2026-12-01T22:08:36.402Z
  license: MIT
  engines: {"node": "^22.22.3 || ^24.15.0 || >=26.0.0"}
  peerDependencies: {"rxjs": "^6.5.3 || ^7.4.0", "zone.js": "~0.15.0 || ~0.16.0", "@angular/compiler": "22.3.2"}
  peerDependenciesMeta: {"zone.js": {"optional": true}, "@angular/compiler": {"optional": true}}
  dependencies: {"tslib": "^2.3.0"}

package: @angular/cli
  dist-tags: {"v6-lts": "6.2.9", "v7-lts": "7.3.10", "v8-lts": "8.3.29", "v9-lts": "9.1.15", "v10-lts": "10.2.4", "v11-lts": "11.2.19", "v12-lts": "12.2.18", "v13-lts": "13.3.11", "v14-lts": "14.2.13", "v15-lts": "15.2.11", "v16-lts": "16.2.16", "v17-lts": "17.3.17", "v18-lts": "18.2.21", "v19-lts": "19.2.27", "next": "22.3.0-rc.0", "v20-lts": "20.3.43", "latest": "22.3.0", "v21-lts": "21.2.32"}
  latest: 22.3.0  published: 2026-11-19T00:40:50.260Z
  license: MIT
  engines: {"npm": "^6.11.0 || ^7.5.6 || >=8.0.0", "node": "^22.22.3 || ^24.15.0 || >=26.0.0", "yarn": ">= 1.13.0"}
  dependencies: {"zod": "4.6.7", "yargs": "18.2.0", "listr2": "11.4.1", "semver": "7.8.6", "jsonc-parser": "3.3.1", "npm-package-arg": "14.0.0", "@inquirer/prompts": "8.8.0", "@schematics/angular": "22.3.0", "@angular-devkit/core": "22.3.0", "@angular-devkit/architect": "0.2203.0", "@angular-devkit/schematics": "22.3.0", "@modelcontextprotocol/server": "2.4.0", "parse5-html-rewriting-stream": "8.1.1", "@listr2/prompt-adapter-inquirer": "4.3.4"}
  bin: {"ng": "bin/ng.js"}

package: @angular/build
  dist-tags: {"v18-lts": "18.2.21", "v19-lts": "19.2.27", "next": "22.3.0-rc.0", "v20-lts": "20.3.43", "latest": "22.3.0", "v21-lts": "21.2.32"}
  latest: 22.3.0  published: 2026-11-19T00:41:45.285Z
  license: MIT
  engines: {"npm": "^6.11.0 || ^7.5.6 || >=8.0.0", "node": "^22.22.3 || ^24.15.0 || >=26.0.0", "yarn": ">= 1.13.0"}
  peerDependencies: {"less": "^4.2.0", "karma": "^6.4.0", "tslib": "^2.3.0", "rollup": "^4.0.0", "vitest": "^4.0.8 || ^5.0.0", "postcss": "^8.4.0", "ng-packagr": "^22.0.0", "typescript": ">=6.0 <6.1", "tailwindcss": "^2.0.0 || ^3.0.0 || ^4.0.0", "@angular/ssr": "^22.3.0", "@angular/core": "^22.0.0", "@angular/compiler": "^22.0.0", "@angular/localize": "^22.0.0", "@angular/compiler-cli": "^22.0.0", "@angular/service-worker": "^22.0.0", "istanbul-lib-instrument": "^6.0.0", "@angular/platform-server": "^22.0.0", "@angular/platform-browser": "^22.0.0"}
  peerDependenciesMeta: {"less": {"optional": true}, "karma": {"optional": true}, "rollup": {"optional": true}, "vitest": {"optional": true}, "postcss": {"optional": true}, "ng-packagr": {"optional": true}, "tailwindcss": {"optional": true}, "@angular/ssr": {"optional": true}, "@angular/core": {"optional": true}, "@angular/localize": {"optional": true}, "@angular/service-worker": {"optional": true}, "istanbul-lib-instrument": {"optional": true}, "@angular/platform-server": {"optional": true}, "@angular/platform-browser": {"optional": true}}
  dependencies: {"sass": "1.108.2", "vite": "8.3.8", "listr2": "11.4.1", "mrmime": "2.0.1", "semver": "7.8.6", "esbuild": "0.28.2", "piscina": "5.3.2", "beasties": "0.5.5", "chokidar": "6.0.0", "rolldown": "1.3.1", "picomatch": "4.0.7", "oxc-parser": "0.158.0", "tinyglobby": "0.2.17", "@babel/core": "8.1.0", "xxhash-wasm": "1.1.0", "browserslist": "^4.26.0", "jsonc-parser": "3.3.1", "magic-string": "1.4.5", "sass-embedded": "1.108.2", "@parcel/watcher": "2.6.0", "@inquirer/confirm": "6.4.0", "https-proxy-agent": "9.1.0", "source-map-support": "0.5.21", "rolldown-plugin-dts": "0.30.1", "@ampproject/remapping": "2.3.0", "@vitejs/plugin-basic-ssl": "2.3.0", "@angular-devkit/architect": "0.2203.0", "parse5-html-rewriting-stream": "8.1.1"}

package: @angular/compiler-cli
  dist-tags: {"v4-lts": "4.4.7", "v5-lts": "5.2.11", "v6-lts": "6.1.10", "v7-lts": "7.2.15", "v8-lts": "8.2.14", "v9-lts": "9.1.13", "v10-lts": "10.2.5", "v11-lts": "11.2.14", "v12-lts": "12.2.17", "v14-lts": "14.3.0", "v13-lts": "13.4.0", "v15-lts": "15.2.10", "v16-lts": "16.2.12", "v17-lts": "17.3.12", "v18-lts": "18.2.14", "v19-lts": "19.2.25", "v20-lts": "20.3.36", "latest": "22.3.2", "next": "22.4.0-next.0", "v21-lts": "21.2.27"}
  latest: 22.3.2  published: 2026-12-01T22:07:59.812Z
  license: MIT
  engines: {"node": "^22.22.3 || ^24.15.0 || >=26.0.0"}
  peerDependencies: {"typescript": ">=6.0 <6.1", "@angular/compiler": "22.3.2"}
  peerDependenciesMeta: {"typescript": {"optional": true}}
  dependencies: {"tslib": "^2.3.0", "yargs": "^18.0.0", "semver": "^7.0.0", "chokidar": "^6.0.0", "@babel/core": "8.1.0", "reflect-metadata": "^0.2.0", "convert-source-map": "^1.5.1", "@jridgewell/sourcemap-codec": "^1.6.0"}
  bin: {"ngc": "bundles/src/bin/ngc.js", "ng-xi18n": "bundles/src/bin/ng_xi18n.js"}

package: @angular/platform-browser
  dist-tags: {"v4-lts": "4.4.7", "v5-lts": "5.2.11", "v6-lts": "6.1.10", "v7-lts": "7.2.15", "v8-lts": "8.2.14", "v9-lts": "9.1.13", "v10-lts": "10.2.5", "v11-lts": "11.2.14", "v12-lts": "12.2.17", "v14-lts": "14.3.0", "v13-lts": "13.4.0", "v15-lts": "15.2.10", "v16-lts": "16.2.12", "v17-lts": "17.3.12", "v18-lts": "18.2.14", "v19-lts": "19.2.25", "v20-lts": "20.3.36", "latest": "22.3.2", "next": "22.4.0-next.0", "v21-lts": "21.2.27"}
  latest: 22.3.2  published: 2026-12-01T22:08:28.309Z
  license: MIT
  engines: {"node": "^22.22.3 || ^24.15.0 || >=26.0.0"}
  peerDependencies: {"@angular/core": "22.3.2", "@angular/common": "22.3.2", "@angular/animations": "22.3.2"}
  peerDependenciesMeta: {"@angular/animations": {"optional": true}}
  dependencies: {"tslib": "^2.3.0"}

package: zone.js
  dist-tags: {"latest": "0.16.3"}
  latest: 0.16.3  published: 2026-09-02T21:25:07.717Z
  license: MIT
  engines: null

package: angular-eslint
  dist-tags: {"rc-v18": "18.0.0-alpha.16", "prerelease-v19": "19.4.1-pr-2451-1", "prerelease-v20": "20.0.0-beta.1", "previous": "19.8.1", "latest": "22.8.0", "canary": "22.8.1-alpha.28"}
  latest: 22.8.0  published: 2026-11-18T11:30:41.881Z
  license: MIT
  engines: null
  peerDependencies: {"eslint": "^9.0.0 || ^10.0.0", "typescript": "*", "typescript-eslint": "^8.0.0"}
  dependencies: {"@angular-devkit/core": ">= 22.0.0 < 23.0.0", "@angular-eslint/builder": "22.8.0", "@typescript-eslint/types": "^8.0.0", "@typescript-eslint/utils": "^8.0.0", "@angular-devkit/schematics": ">= 22.0.0 < 23.0.0", "@angular-eslint/schematics": "22.8.0", "@angular-eslint/eslint-plugin": "22.8.0", "@angular-eslint/template-parser": "22.8.0", "@angular-eslint/eslint-plugin-template": "22.8.0"}

package: @angular-eslint/eslint-plugin
  dist-tags: {"tmp": "4.2.0-tmp.0", "patch": "4.3.1", "next": "17.0.0-alpha.0", "rc-v18": "18.0.0-alpha.16", "prerelease-v19": "19.4.1-pr-2451-1", "prerelease-v20": "20.0.0-beta.1", "previous": "19.8.1", "latest": "22.8.0", "canary": "22.8.1-alpha.28"}
  latest: 22.8.0  published: 2026-11-18T11:31:34.733Z
  license: MIT
  engines: null
  peerDependencies: {"eslint": "^9.0.0 || ^10.0.0", "typescript": "*", "@typescript-eslint/utils": "^8.0.0"}
  dependencies: {"ts-api-utils": "^2.1.0", "@angular-eslint/utils": "22.8.0", "@angular-eslint/bundled-angular-compiler": "22.8.0"}

package: @angular-eslint/eslint-plugin-template
  dist-tags: {"tmp": "4.2.0-tmp.0", "patch": "4.3.1", "next": "17.0.0-alpha.0", "rc-v18": "18.0.0-alpha.16", "prerelease-v19": "19.4.1-pr-2451-1", "prerelease-v20": "20.0.0-beta.1", "previous": "19.8.1", "latest": "22.8.0", "canary": "22.8.1-alpha.28"}
  latest: 22.8.0  published: 2026-11-18T11:30:37.869Z
  license: MIT
  engines: null
  peerDependencies: {"eslint": "^9.0.0 || ^10.0.0", "typescript": "*", "@typescript-eslint/types": "^8.0.0", "@typescript-eslint/utils": "^8.0.0", "@angular-eslint/template-parser": "22.8.0"}
  dependencies: {"aria-query": "5.3.2", "axobject-query": "4.1.0", "@angular-eslint/utils": "22.8.0", "@angular-eslint/bundled-angular-compiler": "22.8.0"}

package: @angular-eslint/template-parser
  dist-tags: {"tmp": "4.2.0-tmp.0", "patch": "4.3.1", "next": "17.0.0-alpha.0", "rc-v18": "18.0.0-alpha.16", "prerelease-v19": "19.4.1-pr-2451-1", "prerelease-v20": "20.0.0-beta.1", "previous": "19.8.1", "latest": "22.8.0", "canary": "22.8.1-alpha.28"}
  latest: 22.8.0  published: 2026-11-18T11:29:57.549Z
  license: MIT
  engines: null
  peerDependencies: {"eslint": "^9.0.0 || ^10.0.0", "typescript": "*"}
  dependencies: {"eslint-scope": "9.1.2", "@angular-eslint/bundled-angular-compiler": "22.8.0"}

package: @analogjs/vitest-angular
  dist-tags: {"alpha": "3.0.0-alpha.99", "latest": "3.0.1", "beta": "3.1.0-beta.30"}
  latest: 3.0.1  published: 2026-11-30T18:27:53.968Z
  license: MIT
  engines: null
  peerDependencies: {"vitest": "^4.0.7 || ^5.0.0", "zone.js": ">=0.15.0", "@angular-devkit/architect": ">=0.2000.0 < 0.2300.0", "@angular-devkit/schematics": "^20.0.0 || ^21.0.0 || ^22.0.0", "@analogjs/vite-plugin-angular": "*"}
  peerDependenciesMeta: {"zone.js": {"optional": true}, "@angular-devkit/architect": {"optional": true}, "@angular-devkit/schematics": {"optional": true}}
  dependencies: {"oxc-transform": "^0.124.0"}

package: @analogjs/vite-plugin-angular
  dist-tags: {"alpha": "3.0.0-alpha.99", "latest": "3.0.1", "beta": "3.1.0-beta.30"}
  latest: 3.0.1  published: 2026-11-30T18:28:35.939Z
  license: MIT
  engines: null
  peerDependencies: {"@angular/build": "^20.0.0 || ^21.0.0 || ^22.0.0"}
  peerDependenciesMeta: {"vite": {"optional": true}, "@angular/build": {"optional": true}}
  dependencies: {"obug": "^2.1.1", "rolldown": "^1.3.1", "es-toolkit": "^1.45.1", "oxc-parser": "^0.124.0", "tinyglobby": "^0.2.15", "magic-string": "^0.30.21", "oxc-resolver": "^11.19.1"}

package: vitest-browser-angular
  dist-tags: {"latest": "0.5.1"}
  latest: 0.5.1  published: 2026-09-16T15:24:19.453Z
  license: MIT
  engines: {"node": "^18.0.0 || ^20.0.0 || >=22.0.0"}
  peerDependencies: {"vitest": "^2.1.0 || ^3.0.0 || ^4.0.0 || ^5.0.0", "@angular/core": ">=20.0.0 <23.0.0", "@angular/router": ">=20.0.0 <23.0.0", "@vitest/browser": "^2.1.0 || ^3.0.0 || ^4.0.0-0 || ^5.0.0"}

package: @kimen/angular
  dist-tags: {"bootstrap": "0.0.0", "latest": "0.10.0"}
  latest: 0.10.0  published: 2026-12-08T13:12:31.434Z
  license: Apache-2.0
  engines: null
  peerDependencies: {"rxjs": "^7.8.0", "@angular/core": "^22.0.0", "@angular/forms": "^22.0.0"}
  dependencies: {"tslib": "2.9.1", "@kimen/elements": "0.10.0"}

~~~~~

## Selected publish dates

(lines 1-6 of the source file)

~~~~~
@angular/core 22.0.0 published 2026-06-03T13:04:10.790Z
@angular/core 22.3.2 published 2026-12-01T22:08:36.402Z
@angular/build 22.0.0 published 2026-06-03T13:34:50.816Z
@angular/build 22.3.0 published 2026-11-19T00:41:45.285Z
@kimen/angular 0.9.0 published 2026-12-02T12:23:34.243Z
@kimen/angular 0.10.0 published 2026-12-08T13:12:31.434Z
~~~~~
