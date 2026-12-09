#!/bin/sh
# rivet-dev app-shot APP OUT.png [VAR=VALUE…]: build APP and draw its window with its sample data in
# the Rivet scheme (the website's pink, its light version when a pair asks for light), at 1280x800,
# in a throwaway home, as the README pictures are made. VAR=VALUE pairs set the scene
# (RIVET_STOPWATCH_PREFS=general, RIVET_STOPWATCH_THEME=light).
set -e
[ $# -ge 2 ] || { echo "Usage: utilities/rivet-dev app-shot APP OUT.png [VAR=VALUE…]" >&2; exit 1; }
cd "$(dirname "$0")/../.."
. utilities/lib/apps.sh
. utilities/lib/shot-palette.sh
app_select "$1"
case "$2" in /*) OUT=$2 ;; *) OUT="$OLDPWD/$2" ;; esac
shift 2
cargo build -q -p "$PKG"
T="$(mktemp -d /tmp/rivet-app-shot-XXXXXX)"
mkdir -p "$T/home"
shot_palette "$T/config" "$@"
env HOME="$T/home" TMPDIR="$T" XDG_CONFIG_HOME="$T/config" XDG_DATA_HOME="$T/data" XDG_CACHE_HOME="$T/cache" RIVET_SHOT_SIZE="${RIVET_SHOT_SIZE:-1280x800}" "$@" "$(pwd)/target/debug/$BIN" --screenshot "$OUT"
rm -rf "$T"
echo "Saved $OUT"
