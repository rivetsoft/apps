#!/bin/sh
# Put an app's FreeBSD download (utilities/lib/freebsd-release.sh, in dist/) on its release, draft
# or published, and say how to install it in the release's notes. Run by the Release workflow.
#
#   sh utilities/lib/freebsd-attach.sh notes            upload, and add the notes
#   sh utilities/lib/freebsd-attach.sh notes --notes    only print the section for the notes
set -eu
cd "$(dirname "$0")/../.."
. ./utilities/lib/apps.sh
app_select "${1:?which app}"
VERSION=$(app_version)
TAG=$TAG_PREFIX$VERSION
NAME="$DIST_NAME-$VERSION-x86_64-freebsd"

section() {
    if [ -n "$COMPOSITOR" ]; then
        compositor_section
        return
    fi
    cat <<EOF
### FreeBSD (alpha)

The FreeBSD download is early: some things are missing or rough. For FreeBSD 15 on x86_64, download
\`$NAME.tar.gz\`, then:

\`\`\`sh
tar xzf $NAME.tar.gz
cd $NAME
sh ./install.sh       # $BIN in ~/.local/bin${LAUNCHER:+, and $TITLE in your app launcher}
\`\`\`

EOF
    case "$APP_ID" in
        reader) printf '%s\n\n' "It opens PDFs with FreeBSD's PDFium: \`sudo pkg install pdfium\`." ;;
        cinema) printf '%s\n\n' "It plays with FreeBSD's libmpv: \`sudo pkg install mpv\`." ;;
        shell) printf '%s\n\n' "Its lock screen checks your password through unix-selfauth-helper (without it, there's no Lock): \`sudo pkg install unix-selfauth-helper\`." ;;
    esac
}

# Softcore's: installed for everyone by its own install.sh, with the libraries and the seat it
# needs from FreeBSD (its manual's FreeBSD section).
compositor_section() {
    cat <<EOF
### FreeBSD (alpha)

The FreeBSD download is early: some things are missing or rough, and screen sharing and freezing
apps in the background are Linux-only for now. For FreeBSD 15 on x86_64, download \`$NAME.tar.gz\`, then:

\`\`\`sh
sudo pkg install wayland libinput libudev-devd seatd mesa-libs libdrm libxkbcommon libdisplay-info drm-kmod
tar xzf $NAME.tar.gz
cd $NAME
./install.sh               # asks for your password, then installs Softcore for everyone
\`\`\`

Then turn on seatd and the GPU's driver, and join the video group: the manual's FreeBSD section
has the steps.

EOF
}

if [ "${2:-}" = --notes ]; then
    section
    exit 0
fi
gh release upload "$TAG" "dist/$NAME.tar.gz" "dist/$NAME.tar.gz.sha256" --clobber
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
gh release view "$TAG" --json body -q .body | tr -d '\r' > "$tmp/body"
if grep -q '^### FreeBSD' "$tmp/body"; then
    exit 0
fi
section > "$tmp/section"
# Above the "Follow along" line, which ends every release's notes.
awk -v f="$tmp/section" 'function put() { while ((getline l < f) > 0) print l; done = 1 }
    /^Follow along: / && !done { put() } { print }
    END { if (!done) { print ""; put() } }' "$tmp/body" > "$tmp/notes"
gh release edit "$TAG" --notes-file "$tmp/notes" >/dev/null
echo "Added the FreeBSD download to $TAG."
