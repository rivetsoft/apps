#!/bin/sh
# An app's FreeBSD download (alpha), built on FreeBSD and tried there:
#
#   sh utilities/lib/freebsd-release.sh notes    dist/rivet-notes-VERSION-x86_64-freebsd.tar.gz
#                                                and its .sha256
#
# The Release workflow runs it in a FreeBSD VM and puts the files on the app's release beside the
# Linux ones (utilities/lib/freebsd-attach.sh). The archive is made like the Linux one, with no
# AppImage and nothing bundled: PDFium and libmpv come from FreeBSD's packages. An app with
# NO_FREEBSD=1 in apps.sh has none. docs/releasing.md.
set -eu
cd "$(dirname "$0")/../.."
. ./utilities/lib/apps.sh
app_select "${1:?which app: sh utilities/lib/freebsd-release.sh APP}"
refuse_held
if [ -n "$NO_FREEBSD" ]; then
    echo "$TITLE has no FreeBSD download (NO_FREEBSD=1 in utilities/lib/apps.sh)." >&2
    exit 1
fi
if [ "$(uname -s)" != FreeBSD ] || [ "$(uname -m)" != amd64 ]; then
    echo "The FreeBSD download is built on FreeBSD, on x86_64." >&2
    exit 1
fi

VERSION=$(app_version)
# x86_64, as Rust calls it (uname says amd64): Rivet Manager looks for Rust's name.
NAME="$DIST_NAME-$VERSION-x86_64-freebsd"
cargo build --profile dist --locked -p "$PKG"
mkdir -p dist
STAGE="dist/$NAME"
rm -rf "$STAGE"
mkdir -p "$STAGE"
strip -o "$STAGE/$BIN" "${CARGO_TARGET_DIR:-target}/dist/$BIN"
if [ -n "$COMPOSITOR" ]; then
    # As its Linux download (release-softcore.sh): its own install.sh, for everyone.
    mkdir -p "$STAGE/docs"
    cp "$APP/install.sh" "$APP/README.md" "$APP/CHANGELOG.md" "$APP/LICENSE-MIT" "$APP/LICENSE-APACHE" "$STAGE/"
    cp "$APP/docs/manual.md" "$STAGE/docs/"
else
    stage_files "$STAGE"
fi
tar -C dist -czf "dist/$NAME.tar.gz" "$NAME"
rm -rf "$STAGE"
(cd dist && sha256sum "$NAME.tar.gz" > "$NAME.tar.gz.sha256")

# What Rivet Manager will do with it: check the sum, unpack, install, ask the version.
try=$(mktemp -d)
trap 'rm -rf "$try"' EXIT
(cd dist && sha256sum -c "$NAME.tar.gz.sha256")
tar -C "$try" -xzf "dist/$NAME.tar.gz"
if [ -n "$COMPOSITOR" ]; then
    # Installed for everyone into a folder of its own (DESTDIR), as a package would be: the VM
    # runs this as root, and its /usr/local stays as it was.
    (cd "$try/$NAME" && DESTDIR=$try/root ./softcore install --system)
    installed=$try/root/usr/local/bin/$BIN
    grep -qx 'Exec=/usr/local/bin/softcore-session' "$try/root/usr/local/share/wayland-sessions/softcore.desktop"
    test -x "$try/root/usr/local/bin/softcore-session"
else
    (cd "$try/$NAME" && HOME=$try XDG_BIN_HOME=$try/bin XDG_DATA_HOME=$try/share sh ./install.sh)
    installed=$try/bin/$BIN
fi
HOME=$try "$installed" --version | tee /dev/stderr | grep -qF "$VERSION"
if ldd "$installed" | tee /dev/stderr | grep -q 'not found'; then
    echo "$BIN links a library this system doesn't have." >&2
    exit 1
fi
# Calendar and Mail sign in to Google with Rivet's client, built in from the repository's secrets.
case "$APP_ID" in
    calendar | mail)
        if [ -n "${RIVET_GOOGLE_CLIENT_ID:-}" ] && ! grep -qaF "$RIVET_GOOGLE_CLIENT_ID" "$try/bin/$BIN"; then
            echo "The build has no Google client ID." >&2
            exit 1
        fi ;;
esac
echo "Built dist/$NAME.tar.gz."
