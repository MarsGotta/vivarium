---
source: https://github.com/webdriverio/desktop-mobile/blob/main/.github/workflows/ci.yml
date: 2026-12-08
---

# WebdriverIO desktop-mobile CI: Tauri E2E called on macos-latest

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## macOS job calling the Tauri E2E workflow

(lines 711-724 of the source file)

~~~~~
  e2e-tauri-macos-arm:
    name: E2E - Tauri [macOS-ARM] - ${{ matrix.test-type }}
    needs: [ detect-changes, build, build-tauri-e2e-app-macos-arm ]
    if: needs.detect-changes.outputs.run_tauri == 'true' && needs.detect-changes.outputs.run_lint_only != 'true'
    strategy:
      fail-fast: false
      matrix:
        test-type: [ "standard", "window", "multiremote", "standalone", "deeplink" ]
    uses: ./.github/workflows/_ci-e2e-tauri-all-providers.reusable.yml
    secrets: inherit
    with:
      os: "macos-latest"
      node-version: "24"
      test-type: ${{ matrix.test-type }}
~~~~~
