#!/bin/sh
# crates/driftpin/sync.sh [COMMIT]: copy rivetsoft/driftpin at COMMIT (its main by default) over this
# folder and record the commit in PINNED. Driftpin is a repository of its own; this copy lets every
# app build from source while that repository is private. Needs access to it through gh or git.
set -e
HERE=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
T="$(mktemp -d /tmp/driftpin-sync-XXXXXX)"
trap 'rm -rf "$T"' EXIT
if command -v gh >/dev/null; then gh repo clone rivetsoft/driftpin "$T/driftpin" -- -q; else git clone -q https://github.com/rivetsoft/driftpin "$T/driftpin"; fi
cd "$T/driftpin"
git checkout -q "${1:-origin/main}"
COMMIT=$(git rev-parse HEAD)
rm -rf "$HERE/src"
cp -r src README.md "$HERE/"
printf 'rivetsoft/driftpin %s\n' "$COMMIT" > "$HERE/PINNED"
echo "driftpin $COMMIT copied; check Cargo.toml against its [package] and [dependencies]"
