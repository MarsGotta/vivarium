---
source: https://github.com/nextest-rs/nextest/blob/main/site/src/docs/machine-readable/junit.md
date: 2026-12-08
---

# cargo-nextest JUnit support

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## JUnit support

(lines 7-30 of the source file)

~~~~~
# JUnit support

Nextest can produce output in the [JUnit/XUnit XML format](https://llg.cubic.org/docs/junit/). This format is widely understood by test analysis tools and libraries.

To enable JUnit support, add this to your [nextest configuration](../configuration/index.md):

```toml title="Basic JUnit configuration in .config/nextest.toml"
[profile.ci.junit]  # this can be some other profile, too
path = "junit.xml"
```

If `--profile ci` is selected on the command line, a JUnit report will be written out to `target/nextest/ci/junit.xml` within the workspace root.

Some notes about the JUnit support:

- There are several slightly different formats all called "JUnit" or "XUnit". Nextest adheres to the [Jenkins XML format](https://llg.cubic.org/docs/junit/).
- Every test binary forms a single `<testsuite>`. Every test forms a single `<testcase>`.
- Standard output and standard error are included for failed and retried tests. (However, [invalid XML characters](https://en.wikipedia.org/wiki/Valid_characters_in_XML) are stripped out.)

## Configuration

Configuration options supported for JUnit reports, within the `junit` section:

`report-name`
~~~~~
