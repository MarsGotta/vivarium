---
source: https://github.com/eslint/eslint/blob/main/docs/src/rules/complexity.md
date: 2026-12-08
---

# ESLint rule complexity

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Front matter

(lines 1-15 of the source file)

~~~~~
---
title: complexity
rule_type: suggestion
related_rules:
- max-depth
- max-lines
- max-lines-per-function
- max-nested-callbacks
- max-params
- max-statements
further_reading:
- https://en.wikipedia.org/wiki/Cyclomatic_complexity
- https://ariya.io/2012/12/complexity-analysis-of-javascript-code
- https://web.archive.org/web/20231210222710/https://craftsmanshipforsoftware.com/2015/05/25/complexity-for-javascript/
- https://web.archive.org/web/20160808115119/http://jscomplexity.org/complexity
~~~~~

## Options

(lines 148-167 of the source file)

~~~~~
## Options

This rule has a number or object option:

* `"max"` (default: `20`) enforces a maximum complexity

* `"variant": "classic" | "modified"` (default: `"classic"`) cyclomatic complexity variant to use

### max

Customize the threshold with the `max` property.

```json
"complexity": ["error", { "max": 2 }]
```

**Deprecated:** the object property `maximum` is deprecated. Please use the property `max` instead.

Or use the shorthand syntax:
~~~~~
