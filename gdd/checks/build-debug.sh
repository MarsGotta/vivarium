#!/bin/sh
# Builds the debug app the whole checks drive: the product's Angular build, then the judge-pinned
# Tauri CLI with the gate's merge config (it clears beforeBuildCommand, so the product's manifest
# scripts never run here). The debug build carries the WebDriver plugin through the Cargo feature
# below, which only this script turns on: the release build (`tauri build`, default features) never
# holds it, and gdd/checks/release.sh reads that.
#
# Usage: sh gdd/checks/build-debug.sh gdd/checks/tauri.gate.json   (from the repository root)
set -eu

CONFIG=${1:?usage: sh gdd/checks/build-debug.sh <tauri merge config>}
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
CONFIG=$(cd "$(dirname "$CONFIG")" && pwd)/$(basename "$CONFIG")

if [ ! -x "$ROOT/ui/node_modules/.bin/ng" ]; then
  echo "build-debug: Vivarium's UI does not exist here: no ui/node_modules/.bin/ng (is ui/ an Angular workspace with its dependencies installed?)" >&2
  exit 1
fi
if [ ! -f "$ROOT/src-tauri/tauri.conf.json" ]; then
  echo "build-debug: Vivarium's app does not exist here: no src-tauri/tauri.conf.json" >&2
  exit 1
fi

mkdir -p "$ROOT/gdd/checks/.reports"  # where the whole checks write their JUnit reports
(cd "$ROOT/ui" && NG_CLI_ANALYTICS=false ./node_modules/.bin/ng build)
cd "$ROOT"
"$ROOT/gdd/checks/node_modules/.bin/tauri" build --debug --no-bundle --ci --config "$CONFIG" --features e2e-webdriver
