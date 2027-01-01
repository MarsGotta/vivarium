#!/bin/sh
# The phone and tablet app: the bridge crate's tests, its iOS-only code under clippy, the pieces the app generates
# (the fixture space, the editor page and the native module), the TypeScript check, ESLint and Jest.
#
# Usage: sh gdd/checks/mobile.sh        (from the repository root, after gdd/checks/install.sh)
# Needs: macOS with Xcode and its iOS SDK; the iOS Rust targets are added here when missing.
set -eu

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"

echo "== mobile: iOS targets"
rustup target add aarch64-apple-ios aarch64-apple-ios-sim

echo "== mobile: bridge tests"
cargo test --locked -p vivarium-mobile

echo "== mobile: clippy on the iOS simulator target"
cargo clippy --locked -p vivarium-mobile --all-targets --target aarch64-apple-ios-sim -- -D warnings

echo "== mobile: generated pieces"
cargo build --locked -p vivarium-mobile --example editor_blocks
(cd mobile && pnpm fixture && pnpm editor)
(cd mobile/native && pnpm ubrn:ios)

echo "== mobile: tsc"
(cd mobile && pnpm exec tsc --noEmit)

echo "== mobile: eslint"
(cd mobile && pnpm lint)

echo "== mobile: jest"
(cd mobile && pnpm exec jest --ci)

echo "mobile: passed"
