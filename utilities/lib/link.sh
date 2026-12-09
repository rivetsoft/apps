#!/bin/sh
# Make a command open the build in this folder (rebuilds are picked up automatically): `rivet-files`,
# or another app's when one is named. The link is to the debug build, so a system-wide one
# lets programs that don't have your own folders on their path (a display manager, a system
# service) run what you are working on.
#   utilities/rivet-dev link               -> /usr/bin/rivet-files  (asks for your password)
#   utilities/rivet-dev link shell         -> /usr/bin/rivet-shell
#   utilities/rivet-dev link --user        -> ~/.local/bin/rivet-files (no password)
#   utilities/rivet-dev link cli --user    -> ~/.local/bin/rivet, the rivet command (apps/rivet-cli)
#   utilities/rivet-dev link [APP] --remove [--user]
set -e
cd "$(dirname "$0")/../.."
. utilities/lib/apps.sh
# The app: named before the command's flags (rivet-dev passes it on as RIVET_APP), or Rivet
# Shell, which has no releases and so isn't in the list the other commands share.
BIN=rivet-files PKG=rivet-files
[ -n "$RIVET_APP" ] && app_select "$RIVET_APP"
DIR=/usr/bin
SUDO=sudo
REMOVE=
for a in "$@"; do
    case "$a" in
        --user) DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"; SUDO=""; mkdir -p "$DIR" ;;
        --remove) REMOVE=1 ;;
        shell | rivet-shell) BIN=rivet-shell PKG=rivet-shell ;;
        cli | rivet-cli) BIN=rivet PKG=rivet-cli ;;
        *) echo "Unknown: $a (an app, shell, cli, --user or --remove)" >&2; exit 1 ;;
    esac
done
EXE="$(pwd)/target/debug/$BIN"
DEST="$DIR/$BIN"
# `rivet` was Rivet Files' command before it was renamed rivet-files: a `rivet` still running
# Files (its old program, the link its install.sh leaves for an older Rivet Manager, a link to its
# AppImage or to an old build) is left alone, and the person is told how to take it away.
if [ "$BIN" = rivet ] && [ -z "$REMOVE" ] && { [ -e "$DEST" ] || [ -L "$DEST" ]; }; then
    case "$(readlink -f "$DEST" 2>/dev/null)" in
        */rivet-files | *Rivet_Files*) files=1 ;;
        *) files= ;;
    esac
    if [ -n "$files" ] || "$DEST" --version 2>/dev/null | grep -q '^Rivet Files'; then
        echo "$DEST is still Rivet Files' old command (Files is rivet-files now); leaving it alone." >&2
        echo "Remove it once nothing you use runs \`rivet\` for Files (rm $DEST), or update Files with Rivet Manager or rivetctl, which removes it. Then run this again." >&2
        exit 1
    fi
fi
if [ -e "$DEST" ] && [ ! -L "$DEST" ]; then
    echo "$DEST is a real file (probably from a package); leaving it alone." >&2
    exit 1
fi
if [ -n "$REMOVE" ]; then
    $SUDO rm -f "$DEST"
    echo "Removed $DEST"
    exit 0
fi
[ -x "$EXE" ] || cargo build -p "$PKG"
$SUDO ln -sfn "$EXE" "$DEST"
echo "$DEST -> $EXE"
