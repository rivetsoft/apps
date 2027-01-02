#!/bin/sh
# Softcore's release (utilities/rivet-dev release softcore; the other apps' is release-app.sh).
#
#   utilities/rivet-dev release softcore           build the archive in dist/ from this commit
#   utilities/rivet-dev release softcore --draft   the same, then a draft GitHub release of the
#                                                  tag already on GitHub (what the Release
#                                                  workflow runs)
#
# Its download is the archive alone: a compositor is started by the login screen, so there is no
# AppImage. The program is built on Ubuntu 24.04 (glibc 2.39), since the compositor's libraries
# are too new for the apps' glibc 2.31 build, and carries libdisplay-info inside it, because
# distributions ship 0.1 to 0.3 under different library names. Tags are softcore-vX.Y.Z, the
# names its 0.1.0 release in rivetsoft/softcore used.
set -eu
cd "$(dirname "$0")/../.."
. ./utilities/lib/apps.sh
app_select softcore

# The newest glibc the download may need: Ubuntu 24.04 and Fedora 40 have 2.39, Debian 13 2.41.
GLIBC_MAX=2.39
LDI_VERSION=0.3.0
LDI_SHA256=6ae77cd937f9cf7d1321d35c116062c4911e8447010a6a713ac4286f7a9d5987
CACHE=${XDG_CACHE_HOME:-$HOME/.cache}/softcore-build

die() {
    echo "$*" >&2
    exit 1
}

# True when dotted version $1 is no newer than $2.
version_le() {
    printf '%s\n%s\n' "$1" "$2" | sort -C -V
}

static_libdisplay_info() {
    prefix=$CACHE/libdisplay-info-$LDI_VERSION
    [ -f "$prefix/lib/libdisplay-info.a" ] && return 0
    for tool in meson ninja; do
        command -v $tool >/dev/null || die "Building libdisplay-info needs $tool (and hwdata)."
    done
    src=$CACHE/libdisplay-info-$LDI_VERSION.tar.xz
    mkdir -p "$CACHE"
    if ! echo "$LDI_SHA256  $src" | sha256sum -c - >/dev/null 2>&1; then
        curl -fL --proto '=https' --retry 3 -o "$src.part" \
            "https://gitlab.freedesktop.org/emersion/libdisplay-info/-/releases/$LDI_VERSION/downloads/libdisplay-info-$LDI_VERSION.tar.xz"
        echo "$LDI_SHA256  $src.part" | sha256sum -c -
        mv "$src.part" "$src"
    fi
    work=$CACHE/libdisplay-info-$LDI_VERSION-src
    rm -rf "$work" "$prefix"
    mkdir -p "$work"
    tar -xJf "$src" -C "$work" --strip-components=1
    meson setup "$work/build" "$work" --prefix="$prefix" --libdir=lib --buildtype=release -Ddefault_library=static >/dev/null
    ninja -C "$work/build" install >/dev/null
    rm -rf "$work"
}

draft=
case "${1:-}" in
    "") ;;
    --draft) draft=1 ;;
    --publish) die "Softcore is built on GitHub, on Ubuntu 24.04: utilities/rivet-dev ship softcore, then live softcore (docs/releasing.md)." ;;
    *) die "utilities/rivet-dev release softcore [--draft]" ;;
esac
[ "$(uname -m)" = x86_64 ] || die "The release download is built on x86_64, not $(uname -m)."
VERSION=$(app_version)
TAG=$TAG_PREFIX$VERSION
NAME=$DIST_NAME-$VERSION-x86_64-linux
[ -z "$(git status --porcelain)" ] || die "Commit your changes first (the release is built from the current commit)."
grep -q "^## $VERSION\$" "$APP/CHANGELOG.md" || die "$APP/CHANGELOG.md has no section for $VERSION (run utilities/rivet-dev bump softcore)."

static_libdisplay_info
PKG_CONFIG_PATH="$CACHE/libdisplay-info-$LDI_VERSION/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}" \
    SYSTEM_DEPS_LIBDISPLAY_INFO_LINK=static \
    cargo build --profile dist --locked -p "$PKG"

mkdir -p dist
stage=dist/$NAME
rm -rf "$stage"
mkdir -p "$stage/docs"
strip -o "$stage/$BIN" "target/dist/$BIN"
glibc=$(objdump -T "$stage/$BIN" | sed -n 's/.*GLIBC_\([0-9][0-9.]*\).*/\1/p' | sort -Vu | tail -n 1)
version_le "$glibc" "$GLIBC_MAX" || die "The program needs glibc $glibc, newer than $GLIBC_MAX: build it on Ubuntu 24.04, as the Release workflow does."
if objdump -p "$stage/$BIN" | grep -q 'NEEDED.*libdisplay-info'; then
    die "The program still loads libdisplay-info from the system instead of carrying it."
fi
cp "$APP/install.sh" "$APP/README.md" "$APP/CHANGELOG.md" "$APP/LICENSE-MIT" "$APP/LICENSE-APACHE" "$stage/"
cp "$APP/docs/manual.md" "$stage/docs/"
tar -C dist -czf "dist/$NAME.tar.gz" "$NAME"
rm -rf "$stage"
(cd dist && sha256sum "$NAME.tar.gz" >"$NAME.tar.gz.sha256")

# The notes: the README's first picture as it is at the tag, the changelog, how to install.
notes=dist/notes-$DIST_NAME-$VERSION.md
release_shot "$APP/README.md" "$TAG" >"$notes"
awk -v v="## $VERSION" '$0 ~ "^## " { p = ($0 == v) } p' "$APP/CHANGELOG.md" | tail -n +2 >>"$notes"
cat >>"$notes" <<EOF

### Install

Softcore is an early alpha: some things are missing or rough, and it can break.

Rivet Manager and rivet-tui install it and add it to the login screen. Or download \`$NAME.tar.gz\`, then:

\`\`\`sh
tar xzf $NAME.tar.gz
cd $NAME
./install.sh               # asks for your password, then installs Softcore for everyone
./install.sh --uninstall   # takes it all away again
\`\`\`

Log out, and choose Softcore in the login screen's list of sessions.

It needs the libraries a Wayland desktop usually has: libseat, libinput, libgbm, EGL,
libxkbcommon and PipeWire. The program is built for x86_64 and glibc $glibc or newer (Ubuntu
24.04, Fedora 40, Debian 13 and later). Or build it from source: \`cargo build --release -p softcore\`.
EOF
release_follow >>"$notes"
echo "Built dist/$NAME.tar.gz and $notes."

[ -n "$draft" ] || exit 0
if gh release view "$TAG" >/dev/null 2>&1; then
    echo "GitHub already has the $TAG release."
else
    if [ -n "$STABLE" ]; then pre=--prerelease=false; else pre=--prerelease; fi
    gh release create "$TAG" "dist/$NAME.tar.gz" "dist/$NAME.tar.gz.sha256" \
        --verify-tag --draft --title "$TITLE $VERSION" --notes-file "$notes" "$pre" --latest=false
fi
gh release view "$TAG" --json url -q .url
