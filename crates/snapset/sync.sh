#!/bin/sh
# crates/snapset/sync.sh [COMMIT]: copy rivetsoft/snapset at COMMIT (its main by default) over this
# folder and record the commit in PINNED. Snapset is a repository of its own; this copy lets every
# app build from source while that repository is private. Needs access to it through gh or git.
set -e
HERE=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
T="$(mktemp -d /tmp/snapset-sync-XXXXXX)"
trap 'rm -rf "$T"' EXIT
if command -v gh >/dev/null; then gh repo clone rivetsoft/snapset "$T/snapset" -- -q; else git clone -q https://github.com/rivetsoft/snapset "$T/snapset"; fi
cd "$T/snapset"
git checkout -q "${1:-origin/main}"
COMMIT=$(git rev-parse HEAD)
rm -rf "$HERE/src" "$HERE/tests"
cp -r src tests README.md "$HERE/"
rm -f "$HERE"/tests/snapshots/*.new.png "$HERE"/tests/snapshots/*.diff.png
printf 'rivetsoft/snapset %s\n' "$COMMIT" > "$HERE/PINNED"
echo "snapset $COMMIT copied; check Cargo.toml against its [package], [dependencies] and [features]"
