---
source: https://github.com/google/osv-scanner/blob/main/docs/output.md
date: 2026-12-08
---

# OSV-Scanner return codes

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Return codes

(lines 800-810 of the source file)

~~~~~
## Return Codes

| Exit Code | Reason                                                                                       |
| :-------: | -------------------------------------------------------------------------------------------- |
|    `0`    | Packages were found when scanning, but does not match any known vulnerabilities or findings. |
|    `1`    | Packages were found when scanning, and there are vulnerabilities or findings.                |
|  `1-126`  | Reserved for vulnerability result related errors.                                            |
|   `127`   | General Error.                                                                               |
|   `128`   | No packages found (likely caused by the scanning format not picking up any files to scan).   |
| `129-255` | Reserved for non result related errors.                                                      |
~~~~~
