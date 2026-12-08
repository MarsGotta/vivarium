---
source: https://github.com/sverweij/dependency-cruiser/blob/v18.9.0/doc/rules-reference.md and /doc/options-reference.md
date: 2026-12-08
---

# dependency-cruiser 18.9.0: tsConfig and dependencyTypes

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source at tag v18.9.0. Excerpts below are verbatim; only the headings and the line references are added.

## options-reference: tsConfig

(lines 638-691 of the source file)

~~~~~
### `tsConfig`: use a typescript configuration file ('project')

> :shell: command line option equivalent: --ts-config

If dependency-cruiser encounters typescript, it compiles it to understand what it
is looking at. If you have `compilerOptions` in your `tsconfig.json` you think
it should take into account, you can use this option to make it do that.
You might want to do this e.g. if you have `baseDir`/ `paths` keys in your
`tsconfig`, or are using jsx/ tsx outside of a react context.

Dependency-cruiser understands the `extends` configuration in tsconfig's so
if you have a hierarchy of configs, you only need to pass the relevant one.

Sample

```json
"options": {
  "tsConfig": {
    "fileName": "tsconfig.json"
  }
}
```

You can do it even more minimalistic like so (in which case dependency-cruiser will
assume the fileName to be `tsconfig.json`)

```json
"options": {
  "tsConfig": {}
}
```

#### On the command line

```sh
## use the `tsconfig.json` in the current directory into account when looking
## at typescript sources:
dependency-cruiser --ts-config -- src

## use `tsconfig.prod.json for the same purpose:
dependency-cruiser --ts-config tsconfig.prod.json -- src
```

#### Usage notes

- :bulb: The configuration file you can pass as an argument to this option is
  relative to the current working directory.
- :bulb: dependency-cruiser currently only looks at the `compilerOptions` key
  in the tsconfig.json and not at other keys (e.g. `files`, `include` and
  `exclude`).
- :bulb: If you happen to use a [`jsconfig.json`](https://code.visualstudio.com/docs/languages/jsconfig)
  you can pass that as well as the syntax of the `compilerOptions` key
  is the same for both.

~~~~~

## rules-reference: dependencyTypes

(lines 961-1035 of the source file)

~~~~~
### `dependencyTypes` and `dependencyTypesNot`

You might have spent some time wondering why something works on your machine,
but not on other's. Only to discover you _did_ install a dependency, but
_did not_ save it to package.json. Or you already had it in your devDependencies
and started using it in a production source.

To save you from embarrassing moments like this, you can make rules with the
`dependencyTypes` restriction. E.g. to prevent you accidentally depend on a
`devDependency` from anything in `src` add this to your
.dependency-cruiser.js's "forbidden" section:

```json
{
  "name": "not-to-dev-dep",
  "severity": "error",
  "comment": "because an npm i --production will otherwise deliver an unreliably running package",
  "from": { "path": "^src" },
  "to": { "dependencyTypes": ["npm-dev"] }
}
```

Or to detect stuff you npm i'd without putting it in your package.json:

```json
{
  "name": "no-non-package-json",
  "severity": "error",
  "comment": "because an npm i --production will otherwise deliver an unreliably running package",
  "from": { "pathNot": "^(node_modules)" },
  "to": {
    "dependencyTypes": ["unknown", "undetermined", "npm-no-pkg", "npm-unknown"]
  }
}
```

Likewise you can use the inverse `dependencyTypesNot` restriction. E.g. to ensure
type-only imports (e.g. `import type { IYadda } from "./types"`) are used from
`.d.ts` modules and/ or modules called `types.ts`:

```json
{
  "name": "only-type-only",
  "comment": "use explicit 'type' imports to import from type declaration modules",
  "severity": "error",
  "from": {},
  "to": {
    "path": ["types\\.ts$", "\\.d\\.ts$"],
    "dependencyTypesNot": ["type-only"]
  }
}
```

If you don't specify dependencyTypes (or dependencyTypesNot) in a rule, dependency-cruiser
will ignore them in the evaluation of that rule.

#### OK - `unknown`, `npm-unknown`, `undetermined` - I'm officially weirded out - what's that about?

This is a list of the main dependency types dependency-cruiser currently detects.

| dependency type | meaning                                                                                                                                                 | example                   |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------- |
| local           | a module in your own ('local') package                                                                                                                  | "./klont"                 |
| localmodule     | a module in your own ('local') package, but which was in the `resolve.modules` attribute of the webpack config you passed                               | "shared/stuff.ts"         |
| npm             | it's a module in package.json's `dependencies`                                                                                                          | "lodash"                  |
| npm-dev         | it's a module in package.json's `devDependencies`                                                                                                       | "chai"                    |
| npm-optional    | it's a module in package.json's `optionalDependencies`                                                                                                  | "livescript"              |
| npm-peer        | it's a module in package.json's `peerDependencies` - note: deprecated in npm 3, but later on revived.                                                   | "thing-i-am-a-plugin-for" |
| npm-bundled     | it's a module that occurs in package.json's `bundle(d)Dependencies` array                                                                               | "iwillgetbundled"         |
| npm-no-pkg      | it's an npm module - but it's nowhere in your package.json                                                                                              | "forgetmenot"             |
| npm-unknown     | it's an npm module - but there is no (parseable/ valid) package.json in your package                                                                    |                           |
| deprecated      | it's an npm module, but the version you're using or the module itself is officially deprecated                                                          | "some-deprecated-package" |
| core            | it's a (nodejs) core module. B.t.w. you can [influence](./options-reference.md#builtinmodules-influencing-what-to-consider-built-in--core-modules) this | "fs", "node:test"         |
| unknown         | it's unknown what kind of dependency type this is - probably because the module could not be resolved in the first place                                | "loodash"                 |
| undetermined    | the dependency fell through all detection holes.                                                                                                        | "veloci!./raptor"         |
~~~~~
