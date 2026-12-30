#!/bin/sh
# Installs Rivet Lockbox for everyone on this machine: the program in /usr/local/bin, its PAM
# module beside the system's own, its systemd user unit (wanted by Softcore's session), its
# D-Bus activation file and its Secret portal file. It never changes /etc/pam.d: it prints the
# lines that unlock the keyring at login (docs/keyring.md). In a release download it installs
# the files beside it; in the source code it builds them first.
#
#   ./install.sh               install (asks for your password to install)
#   ./install.sh --uninstall   take it away again (the keyring's files in your home stay)
set -e
cd "$(dirname "$0")"
BIN=/usr/local/bin/rivet-lockbox
UNITS=/usr/local/lib/systemd/user
SHARE=/usr/local/share

# Root needs no sudo, and a minimal system may not have it.
as_root() {
    if [ "$(id -u)" = 0 ]; then "$@"; else sudo "$@"; fi
}

# Where this system keeps PAM modules: beside pam_unix.so.
pam_dir() {
    for d in /usr/lib/security /usr/lib64/security /lib/security /lib64/security /usr/lib/x86_64-linux-gnu/security /lib/x86_64-linux-gnu/security /usr/lib/aarch64-linux-gnu/security /lib/aarch64-linux-gnu/security; do
        [ -f "$d/pam_unix.so" ] && { echo "$d"; return; }
    done
    return 1
}

if [ "$1" = "--uninstall" ]; then
    if grep -qs pam_rivet_lockbox /etc/pam.d/*; then
        echo "install.sh: $(grep -ls pam_rivet_lockbox /etc/pam.d/* | tr '\n' ' ')still name pam_rivet_lockbox.so. The lines start with -, so a login works without it, but take them out too."
    fi
    dir=$(pam_dir) || dir=
    [ -z "$dir" ] || as_root rm -f "$dir/pam_rivet_lockbox.so"
    as_root rm -f "$BIN" "$UNITS/rivet-lockbox.service" "$UNITS/softcore-session.target.wants/rivet-lockbox.service" \
        "$SHARE/dbus-1/services/org.rivetsoft.Lockbox1.service" "$SHARE/xdg-desktop-portal/portals/rivet-lockbox.portal"
    # The folders it made, when nothing else is in them now.
    for d in "$UNITS/softcore-session.target.wants" "$UNITS" /usr/local/lib/systemd "$SHARE/dbus-1/services" "$SHARE/dbus-1" \
        "$SHARE/xdg-desktop-portal/portals" "$SHARE/xdg-desktop-portal"; do
        [ ! -d "$d" ] || [ -n "$(ls -A "$d")" ] || as_root rmdir "$d"
    done
    echo "Took Rivet Lockbox away. Your keyring is still in ~/.local/share/rivet-lockbox."
    exit
fi
[ -z "$1" ] || { sed -n '2,9p' "$0" | sed 's/^# \{0,1\}//'; exit 2; }

dir=$(pam_dir) || { echo "install.sh: couldn't find where this system keeps PAM modules (pam_unix.so)." >&2; exit 1; }

if [ -x ./rivet-lockbox ] && [ ! -f Cargo.toml ]; then
    # The release download: the files are already here.
    from=. data=.
else
    command -v cargo >/dev/null || { echo "install.sh: cargo isn't installed (https://rustup.rs)" >&2; exit 1; }
    # Built as you, so the build's files stay yours; only the copying is done as root. In the
    # source code this is apps/rivet-lockbox, and the workspace builds into target/ at the top.
    cargo build --release -p rivet-lockbox -p pam-rivet-lockbox
    from=${CARGO_TARGET_DIR:-../../target}/release data=data
fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# The files name /usr/bin, where a package puts it.
sed "s#/usr/bin/rivet-lockbox#$BIN#" "$data/rivet-lockbox.service" > "$tmp/rivet-lockbox.service"
sed "s#/usr/bin/rivet-lockbox#$BIN#" "$data/org.rivetsoft.Lockbox1.service" > "$tmp/org.rivetsoft.Lockbox1.service"
as_root install -D -m 755 "$from/rivet-lockbox" "$BIN"
as_root install -D -m 755 "$from/libpam_rivet_lockbox.so" "$dir/pam_rivet_lockbox.so"
as_root install -D -m 644 "$tmp/rivet-lockbox.service" "$UNITS/rivet-lockbox.service"
as_root mkdir -p "$UNITS/softcore-session.target.wants"
as_root ln -sf ../rivet-lockbox.service "$UNITS/softcore-session.target.wants/rivet-lockbox.service"
as_root install -D -m 644 "$tmp/org.rivetsoft.Lockbox1.service" "$SHARE/dbus-1/services/org.rivetsoft.Lockbox1.service"
as_root install -D -m 644 "$data/rivet-lockbox.portal" "$SHARE/xdg-desktop-portal/portals/rivet-lockbox.portal"

cat <<EOF
Installed Rivet Lockbox. It starts with a Softcore session; on another desktop, run:

  systemctl --user enable --now rivet-lockbox

To unlock it with your login password, add these lines to the end of /etc/pam.d/greetd (or the
file for your login screen), and the last one to /etc/pam.d/passwd too, so a new login password
changes the keyring's:

  -auth      optional  pam_rivet_lockbox.so helper=$BIN
  -session   optional  pam_rivet_lockbox.so helper=$BIN
  -password  optional  pam_rivet_lockbox.so helper=$BIN

Flatpak apps reach it through the Secret portal in a Softcore session. On another desktop, copy
its file from /usr/share/xdg-desktop-portal/ (such as niri-portals.conf) to
~/.config/xdg-desktop-portal/, add this line under [preferred], and log in again:

  org.freedesktop.impl.portal.Secret=rivet-lockbox;gnome-keyring;
EOF
