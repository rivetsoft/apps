#!/bin/sh
# rivet-dev atspi-e2e [APP…]: Rivet's apps read through a real AT-SPI bus, as Orca reads them.
# Each app runs in a headless Softcore on a private D-Bus session with its own AT-SPI bus (no
# window on any screen, nothing of the desktop this runs under is read or touched), with the
# bus told a screen reader is listening. utilities/lib/atspi-read.py then reads the window
# through libatspi and checks what a screen reader would say: the window by its title, no
# control a person can reach without a name or reading as "unknown", and a button pressed
# through AT-SPI does what a click does. Needs at-spi2-core, dbus and PyGObject with Atspi's
# typelib; builds Softcore and the apps first. ORCA=COMMAND runs Orca too (ORCA=orca where it's
# installed) and prints what it says as the keyboard moves through the first few buttons.
set -e
cd "$(dirname "$0")/../.."
APPS=${*:-rivet-files rivet-calc rivet-manager}
cargo build -q --locked -p softcore $(for a in $APPS; do printf ' -p %s' "$a"; done)
BIN="${CARGO_TARGET_DIR:-$(pwd)/target}/debug"
for l in /usr/lib/at-spi-bus-launcher /usr/libexec/at-spi-bus-launcher /usr/lib/at-spi2-core/at-spi-bus-launcher /usr/lib/x86_64-linux-gnu/at-spi-bus-launcher; do
    [ -x "$l" ] && LAUNCHER=$l && break
done
[ -n "$LAUNCHER" ] || { echo "atspi-e2e: at-spi-bus-launcher not found (at-spi2-core)" >&2; exit 1; }
python3 -c "import gi; gi.require_version('Atspi', '2.0')" 2>/dev/null || { echo "atspi-e2e: PyGObject with Atspi's typelib is needed" >&2; exit 1; }
T="$(mktemp -d /tmp/rivet-atspi-XXXXXX)"
trap 'rm -rf "$T"' EXIT
mkdir -m 700 "$T/run"
H="$T/home"
for d in Documents Downloads Music Pictures Projects; do mkdir -p "$H/$d"; done
: > "$H/notes.txt"
. utilities/lib/shot-palette.sh
shot_palette "$T/config"
# The whole session, the services the bus starts for itself included, lives in the throwaway
# folder: its own home and runtime folder, and no gvfs mount.
export LAUNCHER BIN T APPS REPO="$(pwd)" HOME="$H" XDG_RUNTIME_DIR="$T/run" XDG_CONFIG_HOME="$T/config" XDG_DATA_HOME="$T/data" XDG_CACHE_HOME="$T/cache" XDG_STATE_HOME="$T/state" GIO_USE_VFS=local GVFS_DISABLE_FUSE=1 GSETTINGS_BACKEND=memory
env -u WAYLAND_DISPLAY -u DISPLAY -u SOFTCORE_SOCKET -u AT_SPI_BUS_ADDRESS -u DBUS_SESSION_BUS_ADDRESS dbus-run-session -- sh "$REPO/utilities/lib/atspi-e2e-inner.sh"
