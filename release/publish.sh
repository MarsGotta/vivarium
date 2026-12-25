#!/bin/sh
# Publishes what release/build.sh left in release/out/: a GitHub release with the zip, and the cask of the Homebrew tap pointing at it.
# Everyone can see both at once, and a published version is never replaced: a mistake is corrected in the next one. When it stops
# between the two, running it again goes on with the cask, as long as the zip is the very one that was published.
#
# Usage: sh release/publish.sh <folder of the tap's clone>        (from the repository root)
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
tap=${1:?usage: sh release/publish.sh <the clone of MarsGotta/homebrew-tap>}
OUT=release/out
version=$(cargo metadata --no-deps --format-version 1 --locked | node -p 'JSON.parse(require("fs").readFileSync(0)).packages.find((p) => p.name === "vivarium-app").version')
archive="$OUT/Vivarium-$version-arm64.zip"
notes="release/notes/$version.md"
commit=$(cat "$OUT/commit")

for file in "$archive" "$notes" "$tap/.git"; do
  [ -e "$file" ] || { echo "release: $file does not exist" >&2; exit 1; }
done
git fetch -q origin main
git merge-base --is-ancestor "$commit" origin/main || { echo "release: the app was built from $commit, which is not in main" >&2; exit 1; }
git -C "$tap" pull -q --ff-only || { echo "release: $tap is not what is on GitHub" >&2; exit 1; }

sha=$(shasum -a 256 "$archive" | cut -d' ' -f1)
if gh release view "v$version" >/dev/null 2>&1; then
  published=$(gh api "repos/{owner}/{repo}/releases/tags/v$version" --jq ".assets[] | select(.name == \"${archive##*/}\") | .digest")
  if [ "$published" != "sha256:$sha" ]; then
    echo "release: v$version is already published with another zip; raise the version in Cargo.toml" >&2
    exit 1
  fi
  echo "release: v$version is already on GitHub with this zip; only the cask is left"
else
  gh release create "v$version" "$archive" --target "$commit" --title "Vivarium $version" --notes-file "$notes"
fi

mkdir -p "$tap/Casks"
sed -e "s/@VERSION@/$version/" -e "s/@SHA256@/$sha/" release/vivarium.rb > "$tap/Casks/vivarium.rb"
git -C "$tap" add Casks/vivarium.rb
git -C "$tap" diff --cached --quiet || git -C "$tap" commit -q -m "vivarium $version"
git -C "$tap" push -q
echo "release: v$version is published. To try it: brew install --cask marsgotta/tap/vivarium"
