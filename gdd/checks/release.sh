#!/bin/sh
# The release gate: reads what the author's own build is made of. The other gates build with
# --debug --no-bundle, so a change can pass all of them and still ship the wrong app:
#   - the WebDriver server the whole checks drive the app with exists only in debug builds
#     (gdd/recipes/desktop-tauri.md, .agents/skills/vivarium-engine/SKILL.md "Tauri commands and events"),
#     so the crate that provides it must be outside the dependency graph of `pnpm exec tauri build`, which
#     takes default features, and the code that starts it must sit under #[cfg(debug_assertions)];
#   - the author builds and installs the macOS app (gdd/constitution.md, "How to work on the product"),
#     so `tauri build` has to bundle it: Tauri's bundler is off unless tauri.conf.json turns it on;
#   - (scenario quiet-3) the checks open the debug app off screen with VIVARIUM_DEBUG_WINDOW=offscreen,
#     and only a debug build may read that setting: the app the author installs opens centered on the
#     screen, takes the keyboard focus and leaves WebKit's background throttling at its default. The code
#     that reads the setting is read for #[cfg(debug_assertions)] (gdd/checks/lib/cfg-guard.mjs), the window
#     is read from tauri.conf.json, and the release binary is built with the features `pnpm exec tauri build`
#     uses (including tauri/custom-protocol), with a stand-in for the UI that `tauri build` would compile,
#     checked to be that production build, and searched for the setting's name.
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
for src in $(find src-tauri/src -name '*.rs'); do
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

# 5. (quiet-3) Only a debug build reads the setting that opens the window off screen: the code that reads
#    it exists, and every mention of it sits under #[cfg(debug_assertions)].
SETTING=VIVARIUM_DEBUG_WINDOW
# What changes WebKit's background throttling from Rust: Tauri's builder and window configuration.
THROTTLING=background_throttling,BackgroundThrottlingPolicy,backgroundThrottling,InactiveSchedulingPolicy
sources=""
for path in src-tauri/src src-tauri/build.rs crates/*/src; do
  [ -e "$path" ] && sources="$sources $path"
done

hits=$(node gdd/checks/lib/cfg-guard.mjs --require-one "$SETTING" $sources)
case $? in
  0) ;;
  1)
    while IFS= read -r hit; do
      fail "${hit%%: *}: $SETTING is read outside #[cfg(debug_assertions)]; only a debug build may read it, so the author's app opens on screen as always"
    done <<EOF
$hits
EOF
    ;;
  2) fail "src-tauri/src:1: no code reads $SETTING; the debug build reads it, under #[cfg(debug_assertions)], to open its window off screen" ;;
  *) echo "release: gdd/checks/lib/cfg-guard.mjs could not read the Rust source under:$sources" >&2; exit 2 ;;
esac

# Every other setting of the debug builds, by its name in the source, sits under the same guard.
others=$(grep -rhoE 'VIVARIUM_DEBUG_[A-Z_]+' $sources | sort -u | paste -sd, -)
if ! hits=$(node gdd/checks/lib/cfg-guard.mjs "$others" $sources); then
  while IFS= read -r hit; do
    fail "${hit%%: *}: ${hit##*: } is read outside #[cfg(debug_assertions)]; only a debug build may read it"
  done <<EOF
$hits
EOF
fi

# 6. (quiet-3) The release build leaves WebKit's background throttling at its default: nothing that sets it
#    is compiled outside a debug build, and no window of tauri.conf.json sets it.
hits=$(node gdd/checks/lib/cfg-guard.mjs "$THROTTLING" $sources)
case $? in
  0) ;;
  1)
    while IFS= read -r hit; do
      fail "${hit%%: *}: ${hit##*: } changes WebKit's background throttling outside #[cfg(debug_assertions)]; the author's app keeps WebKit's default"
    done <<EOF
$hits
EOF
    ;;
  *) echo "release: gdd/checks/lib/cfg-guard.mjs could not read the Rust source under:$sources" >&2; exit 2 ;;
esac

# 7. (quiet-3) The author's window, as tauri.conf.json sets it, opens centered on the screen and takes the
#    keyboard focus: no fixed place, nothing hidden, nothing about throttling, and the window is made from
#    the configuration, where this gate reads it.
problems=$(node -e '
  const conf = JSON.parse(require("fs").readFileSync(process.argv[1], "utf8"));
  const windows = (conf.app && conf.app.windows) || [];
  const problems = [];
  if (windows.length === 0) problems.push("app.windows lists no window: the window of the installed app is set here, centered and taking the focus");
  windows.forEach((w, i) => {
    const at = `app.windows[${i}]`;
    if (w.center !== true) problems.push(`${at}.center is ${JSON.stringify(w.center)}: the window of the installed app opens centered on the screen`);
    if (w.focus === false) problems.push(`${at}.focus is false: the window of the installed app takes the keyboard focus`);
    if (w.focusable === false) problems.push(`${at}.focusable is false: macOS then prevents the window taking the keyboard focus, so the installed app must not set it`);
    if (w.visible === false) problems.push(`${at}.visible is false: the window of the installed app opens shown`);
    if (w.create === false) problems.push(`${at}.create is false: the window is made in code, where this gate cannot read how it opens`);
    for (const key of ["x", "y"]) if (key in w) problems.push(`${at}.${key} is set: the window of the installed app opens centered, not at a fixed place`);
    if ("backgroundThrottling" in w) problems.push(`${at}.backgroundThrottling is set: the installed app keeps the WebKit default`);
    if ("background-throttling" in w) problems.push(`${at}.background-throttling is set (the Tauri alias for backgroundThrottling): the installed app keeps the WebKit default`);
  });
  console.log(problems.join("\n"));
  process.exit(problems.length ? 1 : 0);
' "$CONF")
if [ $? -ne 0 ]; then
  line=$(grep -n '"windows"' "$CONF" | head -1 | cut -d: -f1)
  while IFS= read -r problem; do
    fail "$CONF:${line:-1}: $problem"
  done <<EOF
$problems
EOF
fi

# 8. (quiet-3) The release binary holds no trace of the setting. It is built as the author's build is: the
#    release profile with the features `pnpm exec tauri build` uses, which include tauri/custom-protocol (the
#    Tauri CLI adds it; without it the binary is configured for the dev server, http://localhost:1420, and is
#    not the app the author installs). A stand-in takes the place of the UI that `tauri build` compiles first:
#    Tauri embeds the folder named by build.frontendDist, and the UI is not what is being read here.
stand_in=$(mktemp -d "${TMPDIR:-/tmp}/vivarium-release.XXXXXX") || exit 2
trap 'rm -rf "$stand_in"' EXIT
printf '<!doctype html><title>Vivarium</title>\n' > "$stand_in/index.html"
# A distinctive asset: with tauri/custom-protocol its key is embedded in the binary, and without it no frontend
# asset is. Its presence below proves the binary scanned is the production build, not a development one.
PROBE_ASSET=vv-release-probe.txt
printf 'vivarium release asset probe\n' > "$stand_in/$PROBE_ASSET"
if ! built=$(TAURI_CONFIG="{\"build\":{\"frontendDist\":\"$stand_in\"}}" cargo build --release -p vivarium-app --features tauri/custom-protocol --locked --offline 2>&1); then
  echo "release: cargo build --release failed:" >&2
  echo "$built" | tail -30 >&2
  exit 2
fi
binary=$(echo "$meta" | node -e '
  const meta = JSON.parse(require("fs").readFileSync(0, "utf8"));
  const app = meta.packages.find((p) => p.name === "vivarium-app");
  const bin = app && app.targets.find((t) => t.kind.includes("bin"));
  if (!bin) process.exit(1);
  console.log(`${meta.target_directory}/release/${bin.name}`);
')
if [ -z "$binary" ] || [ ! -f "$binary" ]; then
  echo "release: the release build left no binary${binary:+ at $binary}" >&2
  exit 2
fi
# What the search is read against: a Tauri app of this product, so a name that is missing is missing from the app.
for known in 'tauri://' 'vivarium_engine'; do
  if ! grep -a -q -- "$known" "$binary"; then
    echo "release: $binary does not hold \"$known\", so it is not the app, and what it lacks says nothing" >&2
    exit 2
  fi
done
# The binary must be the production build the author installs: the probe asset's key is embedded only when the
# frontend assets are, which tauri/custom-protocol turns on. A development binary holds the app's name and the
# tauri scheme too, so only the embedded asset tells the two apart.
if ! grep -a -q -- "$PROBE_ASSET" "$binary"; then
  echo "release: $binary embeds no frontend asset (no \"$PROBE_ASSET\" key), so it is not the build the author installs (tauri build enables tauri/custom-protocol); what it lacks says nothing" >&2
  exit 2
fi
for debug_setting in "$SETTING" VIVARIUM_DEBUG_LISTEN VIVARIUM_DEBUG_DICTATION VIVARIUM_DEBUG_APPEARANCE VIVARIUM_DEBUG_NOW; do
  if grep -a -q -- "$debug_setting" "$binary"; then
    line=$(grep -rn -- "$debug_setting" src-tauri/src 2>/dev/null | head -1 | cut -d: -f1,2)
    fail "${line:-src-tauri/src:1}: the release binary contains the string \"$debug_setting\": the code that reads it is compiled into the author's app"
  fi
done

# No setting of the debug builds at all, whatever it is called: a list of names falls behind the code.
debug_names=$(strings -a "$binary" | grep -oE 'VIVARIUM_DEBUG_[A-Z_]*' | sort -u | tr '\n' ' ')
if [ -n "$debug_names" ]; then
  fail "the release binary holds settings that only debug builds may read: $debug_names"
fi

# Nor a command of the debug builds. Their names are read from the code, so that a new one is looked for too.
debug_commands=$(grep -rhoE 'fn debug_[a-z_]+' src-tauri/src/commands | cut -d' ' -f2 | sort -u)
if [ -z "$debug_commands" ]; then
  echo "release: no debug_ command is in src-tauri/src/commands, so nothing can be said of them" >&2
  exit 2
fi
for command in $debug_commands; do
  if grep -a -q -- "$command" "$binary"; then
    line=$(grep -rnE "fn $command\\b" src-tauri/src/commands | head -1 | cut -d: -f1,2)
    fail "$line: the release binary contains the $command command"
  fi
done

# 9. (dictate-4) The installed app can ask macOS for the microphone: it declares the reason macOS shows when it
#    asks, and the entitlement the signed app needs to open it.
if ! grep -q '<key>NSMicrophoneUsageDescription</key>' src-tauri/Info.plist 2>/dev/null; then
  fail "src-tauri/Info.plist:1: it does not declare NSMicrophoneUsageDescription, so macOS would not ask for the microphone"
fi
if ! grep -q '<key>com.apple.security.device.audio-input</key>' src-tauri/Entitlements.plist 2>/dev/null; then
  fail "src-tauri/Entitlements.plist:1: it does not grant com.apple.security.device.audio-input to the signed app"
fi
if ! node -e '
  const conf = JSON.parse(require("fs").readFileSync(process.argv[1], "utf8"));
  process.exit(((conf.bundle || {}).macOS || {}).entitlements === "Entitlements.plist" ? 0 : 1);
' "$CONF"; then
  fail "$CONF:1: bundle.macOS.entitlements does not name Entitlements.plist"
fi

if [ "$broken" -gt 0 ]; then
  echo "release: failed: $broken rule(s) broken"
  exit 1
fi
echo "release: passed: production bundle and window verified, WebDriver and debug settings and commands absent"
