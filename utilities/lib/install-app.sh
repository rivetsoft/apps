#!/bin/sh
# Install @TITLE@ for the current user (no root needed), from a release archive or from source:
#   program       -> ~/.local/bin/@BIN@
#   app launcher  -> ~/.local/share/applications (via @BIN@ --install-desktop-entry)
# In the release archive @BIN@ and @TITLE@ are filled in; from a checkout, run
#   utilities/rivet-dev install ftp     (or notes)
set -e
cd "$(dirname "$0")"
BIN_NAME=${RIVET_INSTALL_BIN:-@BIN@}
if [ -x "./$BIN_NAME" ]; then
    SRC="./$BIN_NAME"                               # release download
else
    cd ../..                                         # a source checkout (utilities/lib)
    cargo build --release -p "${RIVET_INSTALL_PKG:-$BIN_NAME}"
    SRC="target/release/$BIN_NAME"
fi
DEST="${XDG_BIN_HOME:-$HOME/.local/bin}"
# Written through to the disk before it gets its name: a filesystem that holds a new file's
# contents back (XFS) would otherwise leave an empty program under it after a power cut. A sync
# that can't take one file (not GNU's or busybox's) writes everything through.
synced() { sync "$1" 2>/dev/null || sync; }
# Copied beside its place and moved in: a copy that is running (rivet-tui updating itself) goes on
# running, and there is never half a program where it goes.
mkdir -p "$DEST"
NEW="$DEST/.$BIN_NAME.rivet-new-$$"
if ! { cp "$SRC" "$NEW" && chmod 755 "$NEW" && synced "$NEW" && mv -f "$NEW" "$DEST/$BIN_NAME"; }; then
    rm -f "$NEW"
    echo "Couldn't put $BIN_NAME in $DEST." >&2
    exit 1
fi
# The name the program had before a rename (rivet-tui was `rivetctl`, rivet-build was `rivet`) goes
# on running it where it was installed under that name: the old program becomes a link to this
# one, which says its new name when it's run that way. Only a program that says it's the old one
# is ever replaced, so another `rivet` (Rivet Files' command before 0.13.0) is left as it is, and
# nothing is made where there was none.
OLD_BIN=${RIVET_INSTALL_OLD_BIN-@OLD_BIN@}
case "$OLD_BIN" in @*) OLD_BIN= ;; esac
if [ -n "$OLD_BIN" ] && [ -f "$DEST/$OLD_BIN" ] && [ ! -L "$DEST/$OLD_BIN" ] && "$DEST/$OLD_BIN" --version 2>/dev/null | head -n 1 | grep -q "^$OLD_BIN [0-9]"; then
    NEW="$DEST/.$OLD_BIN.rivet-new-$$"
    if ! { ln -s "$BIN_NAME" "$NEW" && mv -f "$NEW" "$DEST/$OLD_BIN"; }; then
        rm -f "$NEW"
        echo "Couldn't make $OLD_BIN in $DEST run $BIN_NAME." >&2
        exit 1
    fi
    echo "$OLD_BIN is $BIN_NAME now. The old name still works for now."
fi
# Libraries the program loads from beside it (Rivet Reader's PDFium): lib/ next to the program's
# folder. A release archive carries them; from source they are downloaded. Each is copied beside
# its place and moved in like the program, so a running copy keeps the one it loaded.
if [ -d ./lib ] && [ "$SRC" = "./$BIN_NAME" ]; then
    LIB="$DEST/../lib"
    (cd ./lib && find . -type d) | while IFS= read -r d; do mkdir -p "$LIB/$d"; done
    (cd ./lib && find . ! -type d) | while IFS= read -r f; do
        NEW="$LIB/$f.rivet-new-$$"
        if ! { cp -P "./lib/$f" "$NEW" && { [ -L "$NEW" ] || synced "$NEW"; } && mv -f "$NEW" "$LIB/$f"; }; then
            rm -f "$NEW"
            echo "Couldn't put $f in $LIB." >&2
            exit 1
        fi
    done
elif [ "$BIN_NAME" = rivet-reader ] && [ "$(uname -s)" = Linux ] && [ -f utilities/lib/pdfium.sh ]; then
    # Only Linux builds are pinned; elsewhere Reader loads the system's (FreeBSD: pkg install pdfium).
    sh utilities/lib/pdfium.sh "$DEST/../lib/rivet-reader"
fi
# Plugins that come with the program (Rivet Shell). The person's own plugins live in
# ~/.local/share/rivet-shell/plugins, so the shell's go in included/, which it treats as its own.
# A release archive has plugins/ beside this script; a source install has them in the checkout.
PLUGINS=
if [ -d ./plugins ]; then
    PLUGINS=./plugins
elif [ "$BIN_NAME" = rivet-shell ] && [ -d apps/rivet-shell/data/plugins ]; then
    PLUGINS=apps/rivet-shell/data/plugins
fi
if [ -n "$PLUGINS" ]; then
    DATA="${XDG_DATA_HOME:-$HOME/.local/share}/rivet-shell/included"
    mkdir -p "$DATA"
    for d in "$PLUGINS"/*/; do
        [ -f "${d}plugin.conf" ] || continue
        name=$(basename "$d")
        rm -rf "$DATA/$name"
        mkdir -p "$DATA/$name"
        cp -a "${d}." "$DATA/$name/"
    done
fi
# A program for the terminal (rivetfetch) has no launcher entry.
if [ -n "${RIVET_INSTALL_LAUNCHER-@LAUNCHER@}" ]; then
    "$DEST/$BIN_NAME" --install-desktop-entry
    echo "Installed $BIN_NAME in $DEST. It is now in your app launcher."
else
    echo "Installed $BIN_NAME in $DEST."
fi
