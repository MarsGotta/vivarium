---
source: https://github.com/actions/runner-images/blob/main/images/macos/macos-26-arm64-Readme.md
date: 2026-12-08
---

# macOS 26 arm64 runner image (macos-latest): installed tools

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Header

(lines 1-12 of the source file)

~~~~~
| Announcements |
|-|
| [[macOS] Xcode 27 is now generally available](https://github.com/actions/runner-images/issues/15397) |
| [[Ubuntu, macOS, Windows] Go 1.24 will be removed from the tool-cache and the default Go version will be updated to 1.26 starting November 18, 2026](https://github.com/actions/runner-images/issues/15253) |
| [[macOS] Azure DevOps macOS 14 Intel runners extended through November 23, 2026](https://github.com/actions/runner-images/issues/15226) |
| [[macOS] macOS 14 Sonoma retirement: GitHub Actions and ADO arm64 on November 2; ADO Intel on November 23](https://github.com/actions/runner-images/issues/13518) |
***
# macOS 26
- OS Version: macOS 26.7.2 (25G332)
- Kernel Version: Darwin 25.6.0
- Image Version: 20261130.0538.1
~~~~~

## Language and runtime lines

~~~~~
- Node.js 24.22.3
- NPM 11.19.1
- Yarn 1.22.22
- Xcode Command Line Tools 26.6.0.0.1781586589
- Safari 27.2 (21625.2.8.18.4)
- SafariDriver 27.2 (21625.2.8.18.4)
- Google Chrome 158.0.8127.89
- Google Chrome for Testing 158.0.8127.88
- Cargo 1.100.1
- Rust 1.100.1
- Rustup 1.29.3
- Clippy 0.1.100
- Rustfmt 1.11.0-stable
~~~~~

## Node.js tool cache

(lines 130-133 of the source file)

~~~~~
#### Node.js
- 22.23.5
- 24.22.3
~~~~~

## Xcode

(lines 156-167 of the source file)

~~~~~

### Xcode
| Version        | Build  | Path                           | Symlinks                                                  |
| -------------- | ------ | ------------------------------ | --------------------------------------------------------- |
| 26.6 (default) | 17F113 | /Applications/Xcode_26.6.app   | /Applications/Xcode_26.6.0.app<br>/Applications/Xcode.app |
| 26.5           | 17F42  | /Applications/Xcode_26.5.app   | /Applications/Xcode_26.5.0.app                            |
| 26.4.1         | 17E202 | /Applications/Xcode_26.4.1.app | /Applications/Xcode_26.4.app                              |
| 26.3           | 17C529 | /Applications/Xcode_26.3.app   | /Applications/Xcode_26.3.0.app                            |
| 26.2           | 17C52  | /Applications/Xcode_26.2.app   | /Applications/Xcode_26.2.0.app                            |
| 26.1.1         | 17B100 | /Applications/Xcode_26.1.1.app | /Applications/Xcode_26.1.app                              |
| 26.0.1         | 17A400 | /Applications/Xcode_26.0.1.app | /Applications/Xcode_26.0.app                              |
~~~~~
