---
source: https://github.com/webdriverio/desktop-mobile/blob/main/.github/workflows/_ci-e2e-tauri-all-providers.reusable.yml
date: 2026-12-08
---

# WebdriverIO desktop-mobile CI: Tauri E2E for all providers (incl. macos-latest)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Header

(lines 1-12 of the source file)

~~~~~
name: Tauri E2E Tests - All Providers

# Description: Runs Tauri E2E tests for all WebDriver providers (external, embedded, CrabNebula) sequentially on a single runner

permissions:
  contents: read

on:
  workflow_call:
    inputs:
      os:
        description: "Operating system to run tests on"
~~~~~

## Runner and macOS Rust note

(lines 66-104 of the source file)

~~~~~

jobs:
  e2e-tauri:
    name: Run
    runs-on: ${{ inputs.os }}
    timeout-minutes: 45
    steps:
      # ══════════════════════════════════════════════════════════════
      # SHARED SETUP (runs once, reused by all providers)
      # ══════════════════════════════════════════════════════════════

      - name: 👷 Checkout Repository
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          ssh-key: ${{ secrets.DEPLOY_KEY }}

      - name: 🛠️ Setup Development Environment
        uses: ./.github/workflows/actions/setup-workspace
        with:
          node-version: ${{ inputs.node-version }}

      - name: 🦀 Install Tauri Runtime Dependencies (Linux)
        if: runner.os == 'Linux'
        shell: bash
        run: |
          echo "Installing Tauri runtime dependencies for Linux..."
          sudo apt-get update
          sudo apt-get install -y \
            libwebkit2gtk-4.1-0 \
            libgtk-3-0t64 \
            libayatana-appindicator3-1

      # Rust needed for external provider (tauri-driver auto-install)
      # Only installed on Linux/Windows where external provider runs
      - name: 🦀 Setup Rust (for tauri-driver auto-install)
        if: inputs.os != 'macos-latest' && inputs.os != 'macos-15-intel'
        shell: bash
        run: rustup update stable && rustup default stable && rustup component add rustfmt
~~~~~

## Embedded provider step

(lines 405-432 of the source file)

~~~~~
      # PROVIDER 2: EMBEDDED (tauri-plugin-webdriver)
      # ══════════════════════════════════════════════════════════════

      - name: 🧹 Cleanup [Embedded]
        if: always() && !inputs.crabnebula_only
        shell: bash
        run: |
          echo "Cleaning up before Embedded provider tests..."
          if [ "${{ runner.os }}" == "Windows" ]; then
            powershell -Command "Get-Process -Name 'tauri-e2e-app' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue" || true
          else
            pkill -9 -f tauri-e2e-app || true
          fi

      - name: 🧪 E2E Tests [Embedded]
        id: test-embedded
        if: ${{ !inputs.crabnebula_only }}
        continue-on-error: true
        shell: pwsh
        working-directory: e2e
        env:
          RUST_BACKTRACE: "1"
          NO_AT_BRIDGE: "1"
          DRIVER_PROVIDER: "embedded"
        run: |
          pnpm run ${{ steps.gen-test.outputs.embedded }}

      - name: 🧹 Post-cleanup [Embedded]
~~~~~
