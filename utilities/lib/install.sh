#!/bin/sh
# Install Rivet Files for the current user (no root needed). Uses the ready-made
# `rivet-files` program next to this script (release download), or builds it from source:
#   binary        -> ~/.local/bin/rivet-files
#   desktop entry -> ~/.local/share/applications/rivet-files.desktop
# Pass --default to also make it the default file manager.
# Pass --uninstall to remove the files this script installs.
set -e
cd "$(dirname "$0")"
# Run from utilities/lib in a source checkout: work from the repository root.
[ -f ../../Cargo.toml ] && cd ../..
BIN="${XDG_BIN_HOME:-$HOME/.local/bin}"
APPS="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICON_HOME="${XDG_DATA_HOME:-$HOME/.local/share}/icons"
# The program was `rivet` before 0.13.0. Only that one is ever touched: a `rivet` that says it's
# Rivet Files, or a link to rivet-files, never another program by that name.
old_files() {
    [ -L "$BIN/rivet" ] && [ "$(readlink -f "$BIN/rivet")" = "$(readlink -f "$BIN/rivet-files" 2>/dev/null)" ] && return 0
    [ -x "$BIN/rivet" ] && "$BIN/rivet" --version 2>/dev/null | head -n 1 | grep -q '^Rivet Files '
}
if [ "${1:-}" = "--uninstall" ]; then
    if old_files; then rm -f "$BIN/rivet"; fi
    rm -f "$BIN/rivet-files" "$APPS/rivet-files.desktop"
    if [ -d "$ICON_HOME/hicolor" ]; then
        find "$ICON_HOME/hicolor" -type f -name 'rivet-files.*' -exec rm -f {} +
    fi
    echo "Removed Rivet Files from this account."
    exit 0
fi
if [ -x ./rivet-files ] && [ ! -d ./apps ]; then
    SRC=./rivet-files                            # release download
else
    cargo build --release -p rivet-files && SRC=target/release/rivet-files   # source checkout
fi
DESKTOP=apps/rivet-files/data/rivet-files.desktop
[ -f "$DESKTOP" ] || DESKTOP=rivet-files.desktop
# install -D isn't in FreeBSD's install, so the folders are made first.
put() {
    mkdir -p "$(dirname "$3")"
    install -m "$1" "$2" "$3"
}
put 755 "$SRC" "$BIN/rivet-files"
# An install from before keeps `rivet` as a link to the new program, so a Rivet Manager or
# rivet-tui from before the rename finds the version it installed. The next one removes it.
if [ -f "$BIN/rivet" ] && [ ! -L "$BIN/rivet" ] && old_files; then
    ln -sfn rivet-files "$BIN/rivet"
fi
mkdir -p "$APPS"
# Logo at every standard size (apps/rivet-files/data/icons in a checkout, icons/ in a release download).
ICONS=apps/rivet-files/data/icons
[ -d "$ICONS" ] || ICONS=icons
(cd "$ICONS" && find hicolor -type f) | while read -r f; do put 644 "$ICONS/$f" "$ICON_HOME/$f"; done
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$ICON_HOME/hicolor" 2>/dev/null || true
sed "s|^Exec=rivet-files|Exec=\"$BIN/rivet-files\"|" "$DESKTOP" > "$APPS/rivet-files.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$APPS" 2>/dev/null || true
if [ "${1:-}" = "--default" ]; then
    xdg-mime default rivet-files.desktop inode/directory
fi
echo "Installed Rivet Files. It is now in your app launcher."
