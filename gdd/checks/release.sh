#!/bin/sh
# The release gate: reads what the author's own build is made of, without building it. The other gates
# build with --debug --no-bundle, so a change can pass all of them and still ship the wrong app:
#   - the WebDriver server the whole checks drive the app with exists only in debug builds
#     (gdd/recipes/desktop-tauri.md, .agents/skills/vivarium-engine/SKILL.md "Tauri commands and events"),
#     so the crate that provides it must be outside the dependency graph of `pnpm exec tauri build`, which
#     takes default features, and the code that starts it must sit under #[cfg(debug_assertions)];
#   - the author builds and installs the macOS app (gdd/constitution.md, "How to work on the product"),
#     so `tauri build` has to bundle it: Tauri's bundler is off unless tauri.conf.json turns it on.
# The debug gates enable the crate with the Cargo feature named in gdd/checks/build-debug.sh.
#
# Usage: sh gdd/checks/release.sh        (from the repository root)
# Exit code: 0 the release build is clean; 1 a rule is broken (each is named with its file and line);
#            2 the repository or a tool cannot be read.
set -u

FEATURE=e2e-webdriver
WEBDRIVER_CRATES='tauri-plugin-wdio-webdriver tauri-plugin-webdriver tauri-driver'

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT" || exit 2
CONF=src-tauri/tauri.conf.json
MANIFEST=src-tauri/Cargo.toml
for file in "$CONF" "$MANIFEST" src-tauri/src/main.rs; do
  if [ ! -f "$file" ]; then
    echo "release: $file does not exist, so there is no app to judge" >&2
    exit 2
  fi
done
for tool in cargo node; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "release: $tool is not on the PATH" >&2
    exit 2
  fi
done

broken=0
fail() {
  echo "release: $1"
  broken=$((broken + 1))
}

# 1. The release dependency graph: default features, no dev dependencies, as `tauri build` resolves it.
if ! tree=$(cargo tree -p vivarium-app -e normal,build --prefix none --locked --offline 2>&1); then
  echo "release: cargo tree failed:" >&2
  echo "$tree" >&2
  exit 2
fi
for crate in $WEBDRIVER_CRATES; do
  if echo "$tree" | grep -q "^$crate "; then
    line=$(grep -n "$crate" "$MANIFEST" | head -1 | cut -d: -f1)
    fail "$MANIFEST:${line:-1}: $crate is in the dependency graph of the release build; make it optional behind the Cargo feature \"$FEATURE\", which only the debug gates enable"
  fi
done

# 2. The feature that carries the crate exists and is not on by default.
if ! meta=$(cargo metadata --no-deps --format-version 1 --locked --offline 2>&1); then
  echo "release: cargo metadata failed:" >&2
  echo "$meta" >&2
  exit 2
fi
if ! reason=$(echo "$meta" | node -e '
  const meta = JSON.parse(require("fs").readFileSync(0, "utf8"));
  const app = meta.packages.find((p) => p.name === "vivarium-app");
  if (!app) { console.log("no package vivarium-app"); process.exit(1); }
  const feature = process.argv[1];
  if (!(feature in app.features)) { console.log(`vivarium-app has no feature "${feature}"`); process.exit(1); }
  const on = new Set();
  const walk = (name) => {
    if (on.has(name)) return;
    on.add(name);
    for (const next of app.features[name] || []) walk(next.replace(/^dep:/, ""));
  };
  walk("default");
  if (on.has(feature)) { console.log(`feature "${feature}" is on by default`); process.exit(1); }
' "$FEATURE"); then
  fail "$MANIFEST:1: $reason; the debug gates build with --features $FEATURE (gdd/checks/build-debug.sh)"
fi

# 3. The code that starts the WebDriver server is compiled only into debug builds.
for src in src-tauri/src/*.rs; do
  awk -v file="$src" '
    /wdio_webdriver|wdio-webdriver/ && $0 !~ /^[[:space:]]*\/\// {
      if (previous !~ /#\[cfg\(.*debug_assertions/) {
        printf "release: %s:%d: the WebDriver plugin is started outside #[cfg(debug_assertions)]\n", file, NR
        bad = 1
      }
    }
    $0 !~ /^[[:space:]]*\/\// && $0 !~ /^[[:space:]]*$/ { previous = $0 }
    END { exit bad }
  ' "$src" || broken=$((broken + 1))
done

# 4. `tauri build` bundles the macOS app.
if ! reason=$(node -e '
  const conf = JSON.parse(require("fs").readFileSync(process.argv[1], "utf8"));
  const bundle = conf.bundle || {};
  if (bundle.active !== true) { console.log(`bundle.active is ${JSON.stringify(bundle.active)}: tauri build produces no app to install`); process.exit(1); }
  const targets = bundle.targets === undefined ? "all" : bundle.targets;
  const list = Array.isArray(targets) ? targets : [targets];
  if (!list.some((t) => ["all", "app", "dmg"].includes(t))) { console.log(`bundle.targets ${JSON.stringify(targets)} leaves out the macOS app`); process.exit(1); }
' "$CONF"); then
  line=$(grep -n '"bundle"' "$CONF" | head -1 | cut -d: -f1)
  fail "$CONF:${line:-1}: $reason"
fi

if [ "$broken" -gt 0 ]; then
  echo "release: failed: $broken rule(s) broken"
  exit 1
fi
echo "release: passed: the release build holds no WebDriver crate and bundles the app"
