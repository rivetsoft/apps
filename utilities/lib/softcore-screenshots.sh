#!/bin/sh
# Regenerate Softcore's picture of its title bars with app icons (docs/screenshots/softcore-title-bars.png):
# a headless Softcore drawing in software, in Aged Beige and the Rivet scheme, with Rivet Files and
# Rivet Terminal in a throwaway home.
# No window opens on your screen and nothing of yours is read.
#
#   utilities/rivet-dev softcore-screenshots
set -e
cd "$(dirname "$0")/../.."
cargo build -q -p softcore -p rivet-files -p rivet-terminal
ROOT="$(pwd)"
OUT="$ROOT/docs/screenshots/softcore-title-bars.png"
BIN="$ROOT/target/debug"
T="$(mktemp -d /tmp/rivet-softcore-docs-XXXXXX)"
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/home/Projects" "$T/home/Pictures" "$T/home/Documents" "$T/config/softcore" "$T/data/applications" "$T/data/icons/hicolor/scalable/apps" "$T/run"
chmod 700 "$T/run"
for a in rivet-files rivet-terminal; do
    cp apps/$a/data/$a.desktop "$T/data/applications/"
    cp apps/$a/data/$a-modern.svg "$T/data/icons/hicolor/scalable/apps/$a.svg"
done
cat > "$T/config/softcore/settings" <<CONF
title_bars=on
animations=off
CONF
. utilities/lib/shot-palette.sh
shot_palette "$T/config"
cat > "$T/run.sh" <<'CONF'
cd "$HOME"
"$BIN/softcore" --headless --size 1280x800 > "$T/softcore.log" 2>&1 &
pid=$!
for i in $(seq 100); do grep -q '^SOFTCORE_SOCKET=' "$T/softcore.log" && break; sleep 0.2; done
export WAYLAND_DISPLAY="$(sed -n 's/^WAYLAND_DISPLAY=//p' "$T/softcore.log" | head -1)"
export SOFTCORE_SOCKET="$(sed -n 's/^SOFTCORE_SOCKET=//p' "$T/softcore.log" | head -1)"
"$BIN/rivet-files" "$HOME" > "$T/files.log" 2>&1 &
files=$!
sleep 4
printf 'PS1="rivet@demo ~ > "\n' > "$T/bashrc"
"$BIN/rivet-terminal" -e bash --rcfile "$T/bashrc" -i > "$T/terminal.log" 2>&1 &
term=$!
sleep 6
"$BIN/softcore" msg screenshot "$T/shot.png"
sleep 3
kill $term $files $pid
wait
CONF
env -u DISPLAY -u WAYLAND_DISPLAY -u SOFTCORE_SOCKET HOME="$T/home" XDG_CONFIG_HOME="$T/config" XDG_DATA_HOME="$T/data" XDG_CACHE_HOME="$T/cache" \
    XDG_RUNTIME_DIR="$T/run" RIVET_STYLE=beige SOFTCORE_SOFTWARE=1 BIN="$BIN" T="$T" dbus-run-session -- sh "$T/run.sh"
cp "$T/shot.png" "$OUT" || { cat "$T/softcore.log"; exit 1; }
echo "Saved $OUT"
