#!/bin/sh
# Sets up a fresh copy of the repository for the gates: the judges' tools, pinned apart from the
# product under gdd/checks/, then the product's own dependencies when their manifests exist.
#
# Usage: sh gdd/checks/install.sh        (from the repository root)
# Needs: Node 26 with npm, Python 3, curl, shasum, rustup (the product's rust-toolchain.toml).
# Idempotent: what is already installed at its pinned version is kept.
set -eu

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
CHECKS="$ROOT/gdd/checks"
cd "$ROOT"

# JavaScript judges (ESLint, dependency-cruiser, ngc, the Tauri CLI, WebdriverIO, Playwright).
(cd "$CHECKS" && npm ci --no-audit --no-fund)
"$CHECKS/node_modules/.bin/playwright" install webkit

# lizard, the Rust complexity judge, with hashed requirements.
if [ ! -x "$CHECKS/.venv/bin/lizard" ]; then
  python3 -m venv "$CHECKS/.venv"
fi
"$CHECKS/.venv/bin/python" -m pip install --quiet --disable-pip-version-check --require-hashes -r "$CHECKS/requirements.txt"

# cargo-deny, the dependency-ban judge: the maintainers' build, checked against its published SHA-256.
DENY_VERSION=0.22.3
DENY_TARGET=aarch64-apple-darwin
DENY_SHA256=be9bf38764d7b87998a27cd1897e507161bd6ac18fca12609cb292b6853ba4c9
DENY="$CHECKS/.tools/cargo-deny"
if [ ! -x "$DENY" ] || [ "$("$DENY" --version)" != "cargo-deny $DENY_VERSION" ]; then
  mkdir -p "$CHECKS/.tools"
  archive="$CHECKS/.tools/cargo-deny.tar.gz"
  curl -fsSL -o "$archive" "https://github.com/EmbarkStudios/cargo-deny/releases/download/$DENY_VERSION/cargo-deny-$DENY_VERSION-$DENY_TARGET.tar.gz"
  echo "$DENY_SHA256  $archive" | shasum -a 256 -c -
  tar -xzf "$archive" -C "$CHECKS/.tools" --strip-components 1 "cargo-deny-$DENY_VERSION-$DENY_TARGET/cargo-deny"
  rm -f "$archive"
fi

# The product's own dependencies, once it has them.
if [ -f "$ROOT/pnpm-lock.yaml" ]; then
  pnpm install --frozen-lockfile
fi
if [ -f "$ROOT/Cargo.lock" ]; then
  cargo fetch --locked
fi
