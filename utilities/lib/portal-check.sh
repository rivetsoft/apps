#!/usr/bin/env bash
# Asks xdg-desktop-portal through Rivetsoft's own backends, on a bus of its own, the way an app
# does: no window opens and the session you're in isn't touched. Rivet Shell's questions answer
# Yes by themselves (RIVET_PORTAL_ANSWER), and a stand-in notification server takes the
# notifications. It asks as Softcore on its own and as the Rivetsoft desktop, and checks that
# softcore-portals.conf chose every backend both times. docs/portal.md says what each answers.
#
#   utilities/lib/portal-check.sh [TARGET_DIR]
#
# TARGET_DIR holds the built rivet-shell and softcore (\$CARGO_TARGET_DIR/debug, else
# target/debug). Needs dbus-run-session, /usr/lib/xdg-desktop-portal and Python with gi.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
bin="${1:-${CARGO_TARGET_DIR:-$root/target}/debug}"
portal=""
for p in /usr/lib/xdg-desktop-portal /usr/libexec/xdg-desktop-portal; do
    [ -x "$p" ] && portal="$p" && break
done
[ -n "$portal" ] || { echo "portal-check: xdg-desktop-portal isn't installed" >&2; exit 1; }
for b in rivet-shell softcore; do
    [ -x "$bin/$b" ] || { echo "portal-check: no $bin/$b; build it first (cargo build -p $b)" >&2; exit 1; }
done

work="$(mktemp -d)"
trap 'chmod -R u+w "$work" 2>/dev/null; rm -rf "$work" 2>/dev/null || true' EXIT
mkdir -p "$work/portals" "$work/share/dbus-1/services" "$work/config" "$work/runtime" "$work/home"
chmod 700 "$work/runtime"
cp "$root/apps/softcore/data/softcore.portal" "$root/apps/rivet-shell/data/rivet-shell.portal" "$work/portals/"
# With XDG_DESKTOP_PORTAL_DIR set, the portal reads its conf from there and nowhere else.
cp "$root/apps/softcore/data/softcore-portals.conf" "$work/portals/"
cat >"$work/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rivetshell.service" <<EOF
[D-BUS Service]
Name=org.freedesktop.impl.portal.desktop.rivetshell
Exec=$bin/rivet-shell portal
EOF
cat >"$work/share/dbus-1/services/org.freedesktop.impl.portal.desktop.softcore.service" <<EOF
[D-BUS Service]
Name=org.freedesktop.impl.portal.desktop.softcore
Exec=$bin/softcore portal
EOF

# Softcore on its own, then the Rivetsoft desktop, which has no portals.conf of its own and so
# reads Softcore's.
for desktop in softcore Rivetsoft:softcore; do
    echo "As $desktop:"
    env -i PATH="$PATH" HOME="$work/home" USER="${USER:-check}" LANG=C.UTF-8 \
        XDG_RUNTIME_DIR="$work/runtime" XDG_CONFIG_HOME="$work/config" XDG_CONFIG_DIRS="$work/none" \
        XDG_DATA_HOME="$work/share" XDG_DATA_DIRS="$work/share" XDG_DESKTOP_PORTAL_DIR="$work/portals" \
        GSETTINGS_SCHEMA_DIR=/usr/share/glib-2.0/schemas XDG_CURRENT_DESKTOP="$desktop" \
        RIVET_PORTAL_ANSWER=yes PORTAL="$portal" \
        dbus-run-session -- python3 -I "$root/utilities/lib/portal-check.py"
done
