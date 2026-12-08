---
source: https://github.com/sverweij/dependency-cruiser/blob/main/doc/cli.md
date: 2026-12-08
---

# dependency-cruiser CLI: --config/--validate, exit code, --affected

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## err reporter exit code

(lines 117-120 of the source file)

~~~~~
  will exit with exit code _number of violations with severity `error` found_
  in the same fashion linters and test tools do.

See the _depcruise_ target in the [package.json](https://github.com/sverweij/dependency-cruiser/blob/main/package.json#L55)
~~~~~

## --config / --validate

(lines 640-664 of the source file)

~~~~~
### `--config`/ `--validate`

Validates against a list of rules in a configuration file. This defaults to a file
called `.dependency-cruiser.js` (/ `.dependency-cruiser.cjs`/ `.dependency-cruiser.mjs`/
/ `.dependency-cruiser.ts`/, `.dependency-cruiser.cts`/ `.dependency-cruiser.mts`/
`.dependency-cruiser.json`), but you can specify your own rules file, which can
be in json format or a valid node module returning a rules object literal.

```shell
dependency-cruiser -x node_modules --config my.rules.json src spec
```

> _Caveat_: up to version 12, you needed to specify the `--config` command line
> option in order for a config file to be used at all. As of version 13 picking
> up a config file is the default, so you don't need to specify `--config` anymore
> _unless_ you want to have an alternate name or location for it.
> If you want to run _without_ a configuration file use --no-config

> _Tip_: usually you don't need to specify the rules file after --config. However
> if you run `dependency-cruiser --config src`, _src_ will be interpreted as the rules file.
> Which is probably is not what you want. To prevent this, place `--`
> after the last option, like so:
>
> ```
> dependency-cruiser --config -- src
~~~~~

## --affected

(lines 1022-1060 of the source file)

~~~~~
### `--affected`: show modules and their transitive dependents since a git `revision`

Only include modules changed since the revision + all modules that can reach them.
For 'revision' you can use everything git understands as a revision (e.g. a commit
hash, a branch name, a tag, HEAD~1, etc.).

When not specified, _revision_ defaults to `main`.

This can be useful when you want to see the modules that are impacted by a change
you made.

```sh
dependency-cruiser src --affected main -T dot | dot -T svg > affected-example.svg
```

In combination with the `mermaid` reporter you can use it in your github action
workflow to generate a graph of the affected modules and put it in a PR comment
or in the workflow summary:

````yaml
- name: on pull requests emit the affected graph to the step summary with changed modules highlighted
  if: always() && github.event_name == 'pull_request' && github.ref_name != github.event.repository.default_branch
  run: |
    echo '## Modules changed and affected by this PR' >> $GITHUB_STEP_SUMMARY
    echo Modules changed in this PR have a fluorescent green color. All other modules in the graph are those directly or indirectly affected by changes in the green modules. >> $GITHUB_STEP_SUMMARY
    echo '```mermaid' >> $GITHUB_STEP_SUMMARY
    npx dependency-cruiser src test --output-type mermaid --affected ${{github.event.pull_request.base.sha}}  >> $GITHUB_STEP_SUMMARY
    echo '' >> $GITHUB_STEP_SUMMARY
    echo '```' >> $GITHUB_STEP_SUMMARY
````

> This option is 'syntactic sugar' around the `--reaches` option. These invocations
> are equivalent:
>
> ```sh
> dependency-cruiser src --affected -T dot | dot -T svg > affected-with-affectd.svg
> dependency-cruiser src --reaches "$(watskeburt main)" -T dot | dot -T svg > affected-with-reaches.svg
> ```
~~~~~
