#!/bin/sh
# Builds the app people download: the release build, signed with the author's Developer ID, notarized by Apple and zipped, in
# release/out/. It publishes nothing; release/publish.sh does.
#
# It needs, in the keychain of this Mac, a "Developer ID Application" certificate and a notarytool profile:
#   xcrun notarytool store-credentials <name>
# and reads no password itself.
#
# Usage: VIVARIUM_NOTARY_PROFILE=<name> sh release/build.sh        (from the repository root, with nothing uncommitted)
#        sh release/build.sh --unsigned                            (the same app without signing it, to try the build)
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
OUT=release/out
APP="${CARGO_TARGET_DIR:-target}/release/bundle/macos/Vivarium.app"

unsigned=
[ "${1:-}" = "--unsigned" ] && unsigned=yes
if [ -z "$unsigned" ]; then
  : "${VIVARIUM_NOTARY_PROFILE:?name the notarytool profile to use}"
  if [ -n "$(git status --porcelain)" ]; then
    echo "release: there are changes that are not in a commit" >&2
    exit 1
  fi
  APPLE_SIGNING_IDENTITY=$(security find-identity -v -p codesigning | awk '/Developer ID Application/ { print $2; exit }')
  if [ -z "$APPLE_SIGNING_IDENTITY" ]; then
    echo "release: no Developer ID Application certificate in the keychain" >&2
    exit 1
  fi
  export APPLE_SIGNING_IDENTITY
fi

version=$(cargo metadata --no-deps --format-version 1 --locked | node -p 'JSON.parse(require("fs").readFileSync(0)).packages.find((p) => p.name === "vivarium-app").version')
archive="$OUT/Vivarium-$version-arm64.zip"
mkdir -p "$OUT"

sh gdd/checks/release.sh

# The paths of this Mac stay out of the binary.
cargo_home=${CARGO_HOME:-$HOME/.cargo}
RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$ROOT=vivarium --remap-path-prefix=$cargo_home/registry/src=crates --remap-path-prefix=$HOME=~"
export RUSTFLAGS

pnpm --dir ui exec ng build
node release/licenses.mjs "$OUT/LICENSES.txt"
pnpm exec tauri build --bundles app --config release/tauri.json
sh release/check-app.sh "$APP" "$version"

if [ -n "$unsigned" ]; then
  echo "release: $APP is built, not signed: it is only for trying it here"
  exit 0
fi

codesign --verify --deep --strict "$APP"
ditto -c -k --keepParent "$APP" "$OUT/to-notarize.zip"
xcrun notarytool submit "$OUT/to-notarize.zip" --keychain-profile "$VIVARIUM_NOTARY_PROFILE" --wait
xcrun stapler staple "$APP"
spctl --assess --type execute --verbose "$APP"
ditto -c -k --keepParent "$APP" "$archive"
git rev-parse HEAD > "$OUT/commit"
shasum -a 256 "$archive"
