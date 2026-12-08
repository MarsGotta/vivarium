---
source: https://github.com/rust-lang/rust-clippy/blob/rust-1.100.0/book/src/lint_configuration.md
date: 2026-12-08
---

# Clippy lint configuration: complexity, length and nesting thresholds

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## cognitive-complexity-threshold

(lines 536-545 of the source file)

~~~~~
## `cognitive-complexity-threshold`
The maximum cognitive complexity a function can have

**Default Value:** `25`

---
**Affected lints:**
* [`cognitive_complexity`](https://rust-lang.github.io/rust-clippy/main/index.html#cognitive_complexity)
~~~~~

## excessive-nesting-threshold

(lines 716-725 of the source file)

~~~~~
## `excessive-nesting-threshold`
The maximum amount of nesting a block can reside in

**Default Value:** `0`

---
**Affected lints:**
* [`excessive_nesting`](https://rust-lang.github.io/rust-clippy/main/index.html#excessive_nesting)
~~~~~

## too-many-lines-threshold

(lines 1163-1172 of the source file)

~~~~~
## `too-many-lines-threshold`
The maximum number of lines a function or method can have

**Default Value:** `100`

---
**Affected lints:**
* [`too_many_lines`](https://rust-lang.github.io/rust-clippy/main/index.html#too_many_lines)
~~~~~
