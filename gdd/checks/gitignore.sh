#!/bin/sh
# The ignore gate: reads the repository's .gitignore files without running the product and checks
# them against the rules in gdd/checks/gitignore.rules. Two ways to break them:
#   keep <path>    a file the product, its checks or the plan need tracked is hidden by an ignore line, so a
#                  fresh copy of a commit would not hold it and the gates would judge something else;
#   ignore <path>  build output, installed tools or reports are not ignored, so the next `git add` publishes
#                  them in a public history that cannot be taken back.
# The paths need not exist: git matches the patterns against the name alone.
#
# Usage: sh gdd/checks/gitignore.sh gdd/checks/gitignore.rules   (from the repository root)
#        sh gdd/checks/gitignore.sh --help
# Exit code: 0 every rule holds; 1 a rule is broken (each is named with its rules line and, for a hidden
#            file, the .gitignore line that hides it); 2 the rules file or the repository cannot be read.
set -u

usage() {
  echo "usage: sh gdd/checks/gitignore.sh <rules file>   (from the repository root)"
  echo "  rules file lines: 'keep <path>' | 'ignore <path>' | '# comment'"
}
if [ "${1:-}" = "--help" ]; then
  usage
  exit 0
fi
if [ $# -ne 1 ]; then
  usage >&2
  exit 2
fi
RULES=$1

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT" || exit 2
if [ ! -f "$RULES" ]; then
  echo "gitignore: no rules file at $RULES" >&2
  exit 2
fi
if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "gitignore: $ROOT is not a Git work tree, so no ignore line can be read" >&2
  exit 2
fi

checked=0
broken=0
line=0
while read -r kind path extra; do
  line=$((line + 1))
  case "$kind" in '' | '#'*) continue ;; esac
  if [ -z "$path" ] || [ -n "$extra" ] || { [ "$kind" != keep ] && [ "$kind" != ignore ]; }; then
    echo "gitignore: $RULES:$line: expected 'keep <path>' or 'ignore <path>'" >&2
    exit 2
  fi
  checked=$((checked + 1))
  git check-ignore -q --no-index -- "$path"
  status=$?
  if [ "$status" -gt 1 ]; then
    echo "gitignore: $RULES:$line: git could not match $path" >&2
    exit 2
  fi
  if [ "$kind" = keep ] && [ "$status" -eq 0 ]; then
    hider=$(git check-ignore --no-index -v -- "$path" | cut -f1)
    echo "gitignore: $RULES:$line: $path is hidden by $hider; the product needs it tracked"
    broken=$((broken + 1))
  elif [ "$kind" = ignore ] && [ "$status" -eq 1 ]; then
    echo "gitignore: $RULES:$line: $path is not ignored; add its folder to .gitignore so it stays out of git"
    broken=$((broken + 1))
  fi
done <"$RULES"

if [ "$checked" -eq 0 ]; then
  echo "gitignore: $RULES holds no rule, so it judges nothing" >&2
  exit 2
fi
if [ "$broken" -gt 0 ]; then
  echo "gitignore: failed: $broken of $checked rules broken"
  exit 1
fi
echo "gitignore: passed: $checked rules hold"
