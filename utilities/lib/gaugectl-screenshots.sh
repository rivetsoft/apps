#!/bin/sh
# Regenerate gaugectl's pictures (docs/screenshots/gaugectl-*.png): each page and a dialog, drawn
# in Rivet Terminal in memory with gaugectl's made-up readings (GAUGECTL_SAMPLE), in a throwaway
# home and the Rivet scheme, so they never show anyone's real processes or desktop colors.
# No window opens.
set -e
cd "$(dirname "$0")/../.."
cargo build -q -p gaugectl -p rivet-terminal
OUT="$(pwd)/docs/screenshots"
BIN="${CARGO_TARGET_DIR:-$(pwd)/target}/debug"
T="$(mktemp -d /tmp/gaugectl-docs-XXXXXX)"
mkdir -p "$T/home"
. utilities/lib/shot-palette.sh
shot_palette "$T/config"
export HOME="$T/home" TMPDIR="$T" XDG_CONFIG_HOME="$T/config" XDG_DATA_HOME="$T/data" XDG_CACHE_HOME="$T/cache"
unset NO_COLOR
export RIVET_SHOT_SIZE=1280x800 RIVET_SHOT_AFTER=400 GAUGECTL_SAMPLE=1 PATH="$BIN:$PATH"
shot() {
    name=$1
    shift
    env "$@" "$BIN/rivet-terminal" --screenshot "$OUT/$name.png" -e gaugectl
}
shot gaugectl-wide GAUGECTL_SELECT=rustc
shot gaugectl-tree-wide GAUGECTL_TREE=1 GAUGECTL_SELECT=firefox GAUGECTL_DIALOG=tree
shot gaugectl-priority-wide GAUGECTL_SELECT=syncthing GAUGECTL_DIALOG=priority
shot gaugectl-resources-wide GAUGECTL_PAGE=resources
shot gaugectl-file-systems-wide GAUGECTL_PAGE=file-systems
shot gaugectl-no-color-wide NO_COLOR=1 GAUGECTL_FIND=rivet GAUGECTL_EVERYONE=1
rm -rf "$T"
echo "Saved gaugectl-{wide,tree-wide,priority-wide,resources-wide,file-systems-wide,no-color-wide}.png in $OUT"
