---
source: https://github.com/sverweij/dependency-cruiser/blob/main/doc/faq.md
date: 2026-12-08
---

# dependency-cruiser FAQ: TypeScript needs the compiler installed

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## TypeScript dependencies do not show up

(lines 11-41 of the source file)

~~~~~
### Q: TypeScript, CoffeeScript, LiveScript or Vue Single File Component (SFC) dependencies don't show up. How can I fix that?

**A**: Install the compiler you use in the same spot dependency-cruiser is installed (or vv).

For some types of TypeScript dependencies you need to flip a switch,
which is what the next question is about.

<details>
<summary>Background</summary>

Dependency-cruiser doesn't come shipped with the necessary transpilers to
handle these languages. Instead, it uses what is already available in the
environment (see [below](#q-does-this-mean-dependency-cruiser-installs-transpilers-for-all-these-languages)).
You can check if the transpilers are available to dependency-cruiser by
running `dependency-cruiser --info`.

When it turns out they aren't yet:

- if you're running dependency-cruiser as a local (development-)
  dependency (**recommended!**), install the necessary transpilers there.
- if you're running dependency-cruiser as a global install, install
  the necessary transpilers globally as well.
- if you're running dependency-cruiser with npx you can pass the necessary
  compiler(s) with the `-p` option. E.g. to get a list of all incoming and
  outgoing dependencies of a TypeScript file you could use this:
  ```
  npx -p typescript@4.3.5 -p dependency-cruiser@latest dependency-cruiser src -T text --focus src/main/index.ts
  ```

</details>
~~~~~

## Only first-level dependencies (TypeScript)

(lines 85-104 of the source file)

~~~~~
### Q: It looks like dependency-cruiser only detects the first of level dependencies - what is going on (TypeScript)?

![picture illustrating seemingly on the first level of dependencies is found](assets/whoops-no-typescript-compiler.svg)

**_A_**: The most likely cause is that dependency-cruiser can't find the TypeScript
compiler at the same spot you installed it in - see [Q: TypeScript dependencies don't show up. How can I fix that?](#q-typescript-coffeescript-livescript-or-vue-single-file-component-sfc-dependencies-dont-show-up-how-can-i-fix-that)
for a solution.

<details>
<summary>Background</summary>

The graph above is the result of a command like `dependency-cruiser src/index.ts -T dot | dot -T svg > deps.svg`.
As dependency-cruiser got _src/index.ts_ as an explicit argument, it'll scan it.
When no TypeScript compiler is available it'll fall back to the JavaScript one.
As TypeScript looks a lot like JavaScript, it will still find all direct dependencies.
However, when it tries to resolve those dependencies (e.g. _configuration_ in the
example above) it's going to check for extensions it can handle - which will
typically be ".js", ".json", etc. - but not ".ts". As it cannot find the modules
it marks them as unresolvable. This is also why the graph shows them with red
lines and text.
~~~~~
