#!/bin/sh
# Make a release of Rivet FTP or Rivet Notes (Rivet Files' own release is release.sh).
#
#   utilities/rivet-dev release notes            build the archive in dist/ and tag the current
#                                                commit rivet-notes-vVERSION — on this computer only
#   utilities/rivet-dev release notes --publish  the same, then send the code and the tag to GitHub
#                                                and create a GitHub pre-release with the files
#   utilities/rivet-dev release notes --draft    build, then make a draft GitHub release of the tag
#                                                already on GitHub (what the release workflow runs)
#
# Also an AppImage of the same program, except for an app installed for everyone (SYSTEM=1: Rivet
# Greeter), whose archive carries its own install.sh, run with sudo. The archive holds the program (linked for an old glibc, so it runs on older systems too), its
# desktop file and icon, README, CHANGELOG, licenses, and install.sh. These apps are released as
# GitHub pre-releases, so the repository's "latest release" stays Rivet Files'.
set -e
cd "$(dirname "$0")/../.."
. ./utilities/lib/apps.sh
app_select "${RIVET_APP:?which app}"
[ "$APP_ID" != files ] || { echo "Rivet Files is released by release.sh." >&2; exit 1; }
refuse_held

VERSION=$(app_version)
ARCH=$(uname -m)
NAME="$DIST_NAME-$VERSION-$ARCH-linux"
TAG="$TAG_PREFIX$VERSION"
APPIMAGE="$(echo "$TITLE" | tr ' ' _)-$VERSION-$ARCH.AppImage"
BRIDGE="$OLD_NAME-$VERSION-$ARCH-linux"
BRIDGE_TAG="$OLD_NAME-v$VERSION"
# What the GitHub release carries.
ASSETS="dist/$NAME.tar.gz dist/$NAME.tar.gz.sha256"
[ -n "$SYSTEM" ] || ASSETS="$ASSETS dist/$APPIMAGE dist/$APPIMAGE.sha256"

if [ -n "$(git status --porcelain)" ]; then
    echo "Commit your changes first (the release is built from the current commit)." >&2
    exit 1
fi
. ./utilities/lib/publish.sh

# The release under the old name's tag (rivet-welcome-vX.Y.Z, rivetctl-vX.Y.Z, rivet-cli-vX.Y.Z),
# with only the archive, for an app that was renamed: a Rivet Welcome finds it as its own update,
# and its install.sh puts Rivet Manager in place with rivet-welcome running it. Never the latest, and a pre-release while Rivet
# Manager's are. Its tag is made here, and the Release workflow passes over it.
bridge_release() {
    [ -n "$OLD_NAME" ] || return 0
    if [ -n "$STABLE" ]; then BRIDGE_PRE=--prerelease=false; else BRIDGE_PRE=--prerelease; fi
    if gh release view "$BRIDGE_TAG" >/dev/null 2>&1; then
        echo "GitHub already has the $BRIDGE_TAG release."
        return 0
    fi
    gh release create "$BRIDGE_TAG" "dist/$BRIDGE.tar.gz" "dist/$BRIDGE.tar.gz.sha256" \
        --target "$HEAD_COMMIT" ${1:-} "$BRIDGE_PRE" --latest=false \
        --title "$OLD_TITLE $VERSION is $TITLE" \
        --notes "$OLD_TITLE is now $TITLE. This download is for $OLD_TITLE to update itself: it installs $BIN, and ${OLD_BIN:-$OLD_NAME} keeps working as another name for it. To install $TITLE yourself, use the $TAG release."
}
# Publishing: take in GitHub's newer commits first (merged, never rebased: see publish.sh).
if [ "$1" = "--publish" ]; then
    sync_with_github
fi
grep -q "^## $VERSION" "$APP/CHANGELOG.md" || { echo "$APP/CHANGELOG.md has no section for $VERSION (run utilities/rivet-dev bump $APP_ID)." >&2; exit 1; }

# A published version never moves to a different commit; a release whose tag is on an earlier
# commit of this branch (publishing cut short) is finished instead of rebuilt.
HEAD_COMMIT=$(git rev-parse HEAD)
check_tag || { echo "Run utilities/rivet-dev bump $APP_ID, then this again." >&2; exit 1; }
NOTES="dist/notes-$DIST_NAME-$VERSION.md"
if [ -n "$RESUME" ]; then
    if [ ! -f "dist/$NAME.tar.gz" ] || { [ -z "$SYSTEM" ] && [ ! -f "dist/$APPIMAGE" ]; } || [ ! -f "$NOTES" ] || { [ -n "$OLD_NAME" ] && [ ! -f "dist/$BRIDGE.tar.gz" ]; }; then
        echo "$TAG is already made, but its files aren't in dist/ any more." >&2
        echo "Rebuild them from the tag (git checkout $TAG; utilities/rivet-dev release $APP_ID; git checkout main), then run this again." >&2
        exit 1
    fi
    echo "$TAG was made earlier; finishing it (nothing is rebuilt)."
else
RIVET_PKG=$PKG RIVET_BIN=$BIN RIVET_GLIBC_LINK=$LINK_GLIBC ./utilities/lib/portable-build.sh
BIN_PATH=$(RIVET_PKG=$PKG RIVET_BIN=$BIN ./utilities/lib/portable-bin.sh)
ROOT=$(pwd)
# shellcheck disable=SC1091
. ./utilities/lib/ensure-zigbuild.sh
mkdir -p dist
STAGE="dist/$NAME"
rm -rf "$STAGE"
mkdir -p "$STAGE"
strip -o "$STAGE/$BIN" "$BIN_PATH"
./utilities/lib/check-glibc.sh --max "$GLIBC_MAX_VERSION" "$STAGE/$BIN"
# PDFium for Rivet Reader, beside the program, with its licenses.
if [ "$BUNDLE" = pdfium ]; then
    sh ./utilities/lib/pdfium.sh "$STAGE/lib/$BIN" "$STAGE/licenses/pdfium"
    ./utilities/lib/check-glibc.sh --max "$GLIBC_MAX_VERSION" "$STAGE/lib/$BIN/libpdfium.so"
fi
# Rivet Lockbox's PAM module, linked for the same glibc, beside the program.
if [ "$APP_ID" = lockbox ]; then
    triple=$(./utilities/lib/gnu-triple.sh)
    # Zig's linker doesn't search the system's library folders, so libpam.so (libpam0g-dev) is
    # handed to it in a folder of its own.
    pamlib=$CACHE/link-libs-pam
    mkdir -p "$pamlib"
    ln -sf "$(cc -print-file-name=libpam.so)" "$pamlib/libpam.so"
    [ -e "$pamlib/libpam.so" ] || { echo "libpam.so not found: install libpam0g-dev (or pam)" >&2; exit 1; }
    RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-L native=$pamlib" cargo zigbuild --profile dist --locked --target "$triple.${LINK_GLIBC:-$GLIBC_LINK_VERSION}" -p pam-rivet-lockbox
    strip -o "$STAGE/libpam_rivet_lockbox.so" "target/$triple/dist/libpam_rivet_lockbox.so"
    ./utilities/lib/check-glibc.sh --max "$GLIBC_MAX_VERSION" "$STAGE/libpam_rivet_lockbox.so"
fi
stage_files "$STAGE"
tar -C dist -czf "dist/$NAME.tar.gz" "$NAME"
# The same download under the name the app had before (OLD_NAME: rivet-welcome), for a release of
# its own under the old tag, so Rivet Welcome finds it and updates itself into Rivet Manager.
if [ -n "$OLD_NAME" ]; then
    rm -rf "dist/$BRIDGE"
    cp -R "$STAGE" "dist/$BRIDGE"
    tar -C dist -czf "dist/$BRIDGE.tar.gz" "$BRIDGE"
    rm -rf "dist/$BRIDGE"
    (cd dist && sha256sum "$BRIDGE.tar.gz" > "$BRIDGE.tar.gz.sha256")
fi
rm -rf "$STAGE"
(cd dist && sha256sum "$NAME.tar.gz" > "$NAME.tar.gz.sha256")
# The same program as one AppImage file (nothing to install).
[ -n "$SYSTEM" ] || sh ./utilities/lib/appimage.sh "$APP_ID"

release_shot "$APP/README.md" "$TAG" > "$NOTES"
awk -v v="## $VERSION" '$0 ~ "^## " { p = (index($0, v) == 1) } p' "$APP/CHANGELOG.md" | tail -n +2 >> "$NOTES"
if [ -n "$STABLE" ]; then ALPHA=; else ALPHA="
$TITLE is an early alpha: some things are missing or rough, and it can break.
"; fi
if [ "$APP_ID" = lockbox ]; then
cat >> "$NOTES" <<EOF

### Install
$ALPHA
$TITLE is installed for everyone, with its PAM module, so there's no AppImage. Download
\`$NAME.tar.gz\`, then:

\`\`\`sh
tar xzf $NAME.tar.gz
cd $NAME
./install.sh          # asks for your password: $BIN in /usr/local/bin, its PAM module, its user unit
\`\`\`

It prints the lines that unlock it at login, for your login screen's PAM file. \`./install.sh --uninstall\` takes it away again.

Portable $ARCH build, linked against glibc ${LINK_GLIBC:-$GLIBC_LINK_VERSION}. Or build from source: \`cargo build --release -p $PKG -p pam-rivet-lockbox\`.
EOF
elif [ -n "$SYSTEM" ]; then
cat >> "$NOTES" <<EOF

### Install
$ALPHA
$TITLE is installed for everyone, so there's no AppImage. You need greetd, and cage, Sway or
Softcore to show it in. Download \`$NAME.tar.gz\`, then:

\`\`\`sh
tar xzf $NAME.tar.gz
cd $NAME
./install.sh          # asks for your password: $BIN in /usr/local/bin, then $BIN --setup
\`\`\`

It prints the lines for \`/etc/greetd/config.toml\`. \`./install.sh --uninstall\` takes it away again.

Portable $ARCH build, linked against glibc ${LINK_GLIBC:-$GLIBC_LINK_VERSION}. Or build from source: \`cargo build --release -p $PKG\`.
EOF
else
cat >> "$NOTES" <<EOF

### Install
$ALPHA
**AppImage (one file, nothing to install):** download \`$APPIMAGE\`, then

\`\`\`sh
chmod +x $APPIMAGE
./$APPIMAGE
\`\`\`

**Archive:** download \`$NAME.tar.gz\`, then:

\`\`\`sh
tar xzf $NAME.tar.gz
cd $NAME
./install.sh          # $BIN in ~/.local/bin${LAUNCHER:+, and $TITLE in your app launcher}
\`\`\`

Portable $ARCH build, linked against glibc ${LINK_GLIBC:-$GLIBC_LINK_VERSION}. Or build from source: \`cargo build --release -p $PKG\`.
EOF
fi
release_follow >> "$NOTES"

git rev-parse -q --verify "refs/tags/$TAG" >/dev/null || git tag -a "$TAG" -m "$TITLE $VERSION"
if [ -n "$SYSTEM" ]; then
    echo "Built dist/$NAME.tar.gz, tagged $TAG."
else
    echo "Built dist/$NAME.tar.gz and dist/$APPIMAGE, tagged $TAG."
fi
fi

if [ "$1" = "--draft" ]; then
    # The release workflow: the tag is already on GitHub, and a person publishes the draft with
    # utilities/rivet-dev live (docs/releasing.md). Rivet Welcome and the website skip drafts.
    if github_release_exists; then
        echo "GitHub already has the $TAG release."
    else
        if [ -n "$STABLE" ]; then PRE=--prerelease=false; else PRE=--prerelease; fi
        # shellcheck disable=SC2086
        gh release create "$TAG" $ASSETS \
            --verify-tag --draft --title "$TITLE $VERSION" --notes-file "$NOTES" "$PRE"
    fi
    bridge_release --draft
    gh release view "$TAG" --json url -q .url
fi
if [ "$1" = "--publish" ]; then
    push_release
    if github_release_exists; then
        echo "GitHub already has the $TAG release."
    else
        # A full release or a pre-release (STABLE, in apps.sh); never "latest" (Rivet Files').
        if [ -n "$STABLE" ]; then PRE=--prerelease=false; else PRE=--prerelease; fi
        # shellcheck disable=SC2086
        gh release create "$TAG" $ASSETS \
            --title "$TITLE $VERSION" --notes-file "$NOTES" "$PRE" --latest=false
    fi
    bridge_release
    gh release view "$TAG" --json url -q .url
fi
