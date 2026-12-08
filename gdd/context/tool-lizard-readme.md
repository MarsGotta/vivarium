---
source: https://github.com/terryyin/lizard/blob/master/README.rst
date: 2026-12-08
---

# lizard README (languages, metrics, exit code)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Languages and metrics

(lines 40-69 of the source file)

~~~~~
-  Rust
-  Scala
-  Solidity
-  Structured Text (St)
-  Svelte (see `Svelte analysis <docs/svelte-analysis.md>`_)
-  Swift
-  TTCN-3
-  Twig
-  TypeScript (With TSX)
-  VueJS
-  Zig

By default lizard will search for any source code that it knows and mix
all the results together. This might not be what you want. You can use
the "-l" option to select language(s).

It counts

-  the nloc (lines of code without comments),
-  CCN (cyclomatic complexity number),
-  token count of functions,
-  parameter count of functions.

You can set limits for CCN (-C) and the number of parameters (-a).
Functions that exceed these limits will generate warnings. The exit
code of lizard will be non-zero if there are warnings.

This tool actually calculates how complex the code 'looks' rather than
how complex the code really 'is'. People will need this tool because it's
often very hard to get all the included folders and files right when
~~~~~
