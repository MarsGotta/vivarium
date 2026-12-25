#!/bin/sh
# Reads the built app before anyone gets it: its version, the Macs it is for, the licenses it carries, and that nothing of the
# Mac it was built on is in it.
#
# Usage: sh release/check-app.sh <Vivarium.app> <version>
set -eu

app=$1
version=$2
binary="$app/Contents/MacOS/vivarium"
broken=0
fail() { echo "release: $1"; broken=1; }
of() { plutil -extract "$1" raw "$app/Contents/Info.plist"; }

[ "$(of CFBundleShortVersionString)" = "$version" ] || fail "the app says version $(of CFBundleShortVersionString), not $version"
[ "$(of LSMinimumSystemVersion)" = "26.0" ] || fail "the app says it opens on macOS $(of LSMinimumSystemVersion); its interface needs the WebKit of macOS 26"
[ "$(lipo -archs "$binary")" = "arm64" ] || fail "the binary is for $(lipo -archs "$binary"), not only Apple silicon"
[ -s "$app/Contents/Resources/LICENSES.txt" ] || fail "the app does not carry the licenses of what it ships"
if grep -a -q -F -- "$HOME/" "$binary"; then
  fail "the binary holds paths of this Mac, such as $(grep -a -o -E -- "$HOME/[A-Za-z0-9._/-]+" "$binary" | head -1)"
fi

[ "$broken" = 0 ] || exit 1
echo "release: the app is $version, for Apple silicon and macOS 26 or later, with its licenses and no path of this Mac"
