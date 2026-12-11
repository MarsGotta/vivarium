#!/bin/sh
# The form gate: reads the product without running it, each judge with its configuration from
# gdd/checks/. Every judge runs; the gate fails when any of them does, and says which.
#
# Usage: sh gdd/checks/form.sh gdd/checks/clippy.toml gdd/checks/rustfmt.toml \
#          gdd/checks/deny-core.toml gdd/checks/deny-engine.toml gdd/checks/tsconfig.form.json \
#          gdd/checks/eslint.config.mjs gdd/checks/dependency-cruiser.cjs   (from the repository root)
set -u

if [ $# -ne 7 ]; then
  echo "usage: sh gdd/checks/form.sh <clippy.toml> <rustfmt.toml> <deny-core.toml> <deny-engine.toml> <tsconfig.form.json> <eslint.config.mjs> <dependency-cruiser.cjs>" >&2
  exit 2
fi
CLIPPY=$1 RUSTFMT=$2 DENY_CORE=$3 DENY_ENGINE=$4 TSCONFIG=$5 ESLINT=$6 DEPCRUISE=$7

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
CHECKS=gdd/checks
BIN=$CHECKS/node_modules/.bin
failed=""

judge() {
  name=$1
  shift
  echo "== form: $name"
  if ! "$@"; then
    failed="$failed $name"
  fi
}

if [ ! -f Cargo.toml ] || [ ! -f crates/core/Cargo.toml ] || [ ! -f crates/engine/Cargo.toml ] || [ ! -f src-tauri/Cargo.toml ]; then
  echo "form: Vivarium's Rust workspace does not exist here (Cargo.toml with crates/core, crates/engine and src-tauri)" >&2
  failed="$failed rust-workspace"
fi
if [ ! -f ui/tsconfig.app.json ] || [ ! -d ui/src ]; then
  echo "form: Vivarium's UI does not exist here (ui/tsconfig.app.json and ui/src)" >&2
  failed="$failed ui"
fi
if [ -n "$failed" ]; then
  echo "form: failed:$failed" >&2
  exit 1
fi

judge rustfmt cargo fmt --all --check -- --config-path "$RUSTFMT"
judge clippy env CLIPPY_CONF_DIR="$(dirname "$CLIPPY")" cargo clippy --workspace --all-targets --all-features --locked -- \
  -D warnings -D unreachable_pub -F clippy::too_many_lines
judge cargo-deny-core "$CHECKS/.tools/cargo-deny" --manifest-path crates/core/Cargo.toml --locked --config "$DENY_CORE" check bans
judge cargo-deny-engine "$CHECKS/.tools/cargo-deny" --manifest-path crates/engine/Cargo.toml --locked --config "$DENY_ENGINE" check bans
# The app crate links third-party native code (sherpa-onnx, ONNX Runtime) and bundles more crates than the core and
# the engine: its licenses must allow Apache-2.0 distribution. Its config sits beside the others.
judge cargo-deny-app-licenses "$CHECKS/.tools/cargo-deny" --manifest-path src-tauri/Cargo.toml --locked --config "$CHECKS/deny-app.toml" check licenses
judge lizard "$CHECKS/.venv/bin/lizard" --languages rust --CCN 10 --length 1000 --arguments 100 --warnings_only crates src-tauri/src
judge ngc "$BIN/ngc" -p "$TSCONFIG"
judge eslint "$BIN/eslint" --no-inline-config --max-warnings 0 --config "$ESLINT" ui/src
judge dependency-cruiser "$BIN/depcruise" --config "$DEPCRUISE" --ts-config ui/tsconfig.app.json ui/src

if [ -n "$failed" ]; then
  echo "form: failed:$failed" >&2
  exit 1
fi
echo "form: passed"
