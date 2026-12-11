#!/bin/sh
# Arch Linux packages for the released apps, and a pacman repository made from them.
#
#   utilities/rivet-dev arch-pkgbuild [APP… | all]   packaging/arch/<dist>/PKGBUILD at the app's last release
#   utilities/rivet-dev arch-repo [APP… | all]       build those into a pacman repository in dist/arch/
#
# Each PKGBUILD builds the program from GitHub's source archive of the app's release tag, checked
# against its sha256. They're written from the table below and the names in apps.sh, so change
# them here and run arch-pkgbuild again rather than editing one by hand. Held apps are left out.
# With GPGKEY set (a key in gpg's keyring), arch-repo signs every package and the database; the
# Arch repository workflow does that, and publishes the result on the release tagged "arch".
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
. utilities/lib/apps.sh
REPO_NAME=rivet
OUT=dist/arch

# Every app arch-pkgbuild and arch-repo take for "all": released (a release tag, under its name
# now or the one before), not held, not Softcore, which has no package yet, and not Rivet Greeter
# (SYSTEM=1), which its own install.sh installs for everyone. An app that has
# just stopped being held has no tag until its first release, so it waits until then.
released_apps() {
    for a in $ALL_APPS; do
        if (app_select "$a" && [ -z "$HOLD" ] && [ -z "$COMPOSITOR" ] && [ -z "$SYSTEM" ] && has_release); then echo "$a"; fi
    done
}

has_release() {
    [ -n "$(git tag -l "$TAG_PREFIX[0-9]*" | head -n 1)" ] || { [ -n "$OLD_NAME" ] && [ -n "$(git tag -l "$OLD_NAME-v[0-9]*" | head -n 1)" ]; }
}

# What each package says about itself and needs beyond the window libraries. The window
# libraries are loaded at run time (winit, glutin), so ldd doesn't show them; they're listed here.
WINDOW_DEPS="'gcc-libs' 'glibc' 'hicolor-icon-theme' 'libglvnd' 'libxkbcommon' 'libxkbcommon-x11' 'libxcb' 'libx11' 'libxcursor' 'libxi' 'libxrandr' 'wayland' 'fontconfig'"
app_meta() {
    DESC= DEPS=$WINDOW_DEPS OPTDEPS= CONFLICTS= REPLACES=
    case "$APP_ID" in
        files)
            DESC="The file manager your friends will want"
            OPTDEPS="'ffmpeg: video previews and converting video and audio' 'udisks2: mount drives from the sidebar'"
            CONFLICTS="'rivet-files-bin'" ;;
        notes) DESC="Markdown notes kept in plain folders, with tags and tasks" ;;
        edit) DESC="A code editor with a file tree, quick open and syntax colors" ;;
        terminal) DESC="A terminal with tabs and split panes" ;;
        ftp)
            DESC="A two-pane file-transfer client for SFTP"
            DEPS="$DEPS 'openssh'" ;;
        snip)
            DESC="Clip and mark up screenshots"
            OPTDEPS="'grim: take screenshots on Sway, Hyprland and other wlroots compositors' 'wl-clipboard: copy the picture'" ;;
        shell)
            DESC="A desktop shell for Wayland compositors with layer-shell, such as niri, Hyprland and Sway"
            # It links libxkbcommon (found with pkg-config when building) and PAM (the lock screen).
            DEPS="$DEPS 'pam'"
            OPTDEPS="'matugen: desktop colors from the wallpaper' 'wl-clipboard: copy from the launcher and notifications' 'playerctl: music controls' 'networkmanager: Wi-Fi in quick settings' 'bluez-utils: Bluetooth in quick settings' 'power-profiles-daemon: power modes in quick settings' 'polkit: password prompts for apps that need administrator rights'" ;;
        vice)
            DESC="Open, extract and make archives"
            DEPS="$DEPS 'libarchive' 'tar' 'unzip' 'zip'" ;;
        calendar)
            DESC="A calendar kept in plain .ics folders"
            DEPS="$DEPS 'curl'" ;;
        color)
            DESC="Pick colors from the screen and keep them in palettes"
            OPTDEPS="'grim: pick on Sway, Hyprland and other wlroots compositors' 'slurp: choose the point to pick with grim' 'hyprpicker: pick on Hyprland' 'wl-clipboard: copy the color'" ;;
        fetch)
            DESC="A summary of this computer in the terminal, beside Rivet the mascot"
            DEPS="'gcc-libs' 'glibc' 'hicolor-icon-theme'" ;;
        rivetctl)
            DESC="Install, update and build the Rivet apps from the terminal, and serve them to AI assistants over MCP"
            DEPS="'gcc-libs' 'glibc' 'hicolor-icon-theme' 'curl' 'tar' 'coreutils'"
            OPTDEPS="'git: build apps from source' 'rust: build apps from source'" ;;
        cli)
            DESC="The rivet command: make, run, check, picture, bundle and release Rivet apps"
            DEPS="'gcc-libs' 'glibc' 'hicolor-icon-theme' 'git'"
            OPTDEPS="'rust: build and run the apps' 'curl: fetch PDFium for apps that bundle it' 'squashfs-tools: bundle AppImages' 'github-cli: ship and publish releases'"
            # Rivet Files' package had the program /usr/bin/rivet before 0.14.0.
            CONFLICTS="'rivet-files<0.14.0'" ;;
        reader) DESC="Read PDFs and comics, continuous or page by page" ;;
        longshot)
            DESC="Look through the pictures in a folder"
            OPTDEPS="'libheif: HEIC, HEIF and AVIF pictures' 'libjxl: JPEG XL pictures' 'imagemagick: HEIC, AVIF and JPEG XL pictures without libheif or libjxl' 'ffmpeg: HEIC and AVIF pictures without libheif'" ;;
        manager)
            DESC="Install and update the Rivet apps from their GitHub releases"
            DEPS="$DEPS 'curl' 'tar' 'coreutils'"
            # It was the rivet-welcome package, which an upgrade swaps for this one.
            CONFLICTS="'rivet-welcome'" REPLACES="'rivet-welcome'" ;;
        *) echo "No Arch package details for $TITLE in utilities/lib/arch.sh." >&2; return 1 ;;
    esac
}

# The newest release tag of the selected app.
last_tag() {
    git tag -l "$TAG_PREFIX[0-9]*" --sort=-v:refname | head -n 1
}

write_pkgbuild() {
    app_select "$1"
    refuse_held
    app_meta
    tag=$(last_tag)
    if [ -z "$tag" ] && [ -n "$OLD_NAME" ]; then
        echo "$TITLE has no release under its new name yet: packaging/arch/$OLD_NAME stays as it is."
        return 0
    fi
    [ -n "$tag" ] || { echo "$TITLE has no release yet." >&2; return 1; }
    ver=${tag#"$TAG_PREFIX"}
    url="https://github.com/rivetsoft/apps/archive/refs/tags/$tag.tar.gz"
    tmp=$(mktemp -d)
    curl -fsSL --proto '=https' -o "$tmp/src.tar.gz" "$url"
    sum=$(sha256sum "$tmp/src.tar.gz" | cut -d' ' -f1)
    top=$(tar -tzf "$tmp/src.tar.gz" | head -n 1)
    top=${top%%/*}
    # The package as it was named at that tag: Rivet Files' package and program were both
    # `rivet` before 0.13.0.
    was=$(tar -xzOf "$tmp/src.tar.gz" "$top/$APP/Cargo.toml" | sed -n 's/^name = "\(.*\)"/\1/p' | head -n 1)
    if [ -n "$was" ] && [ "$was" != "$PKG" ]; then
        PKG=$was BIN=$was
    fi
    rm -rf "$tmp"
    # Libraries the release carries beside the program (Rivet Reader's PDFium): the same pinned
    # build utilities/lib/pdfium.sh fetches, checked against the same sums, in /usr/lib/$BIN.
    extra_src= bundle=
    if [ "$BUNDLE" = pdfium ]; then
        pb=$(sed -n 's/^BUILD=//p' utilities/lib/pdfium.sh)
        px=$(sed -n 's/.*x86_64) asset=[^ ]* sum=\([0-9a-f]*\).*/\1/p' utilities/lib/pdfium.sh)
        pa=$(sed -n 's/.*aarch64 | arm64) asset=[^ ]* sum=\([0-9a-f]*\).*/\1/p' utilities/lib/pdfium.sh)
        [ -n "$pb" ] && [ -n "$px" ] && [ -n "$pa" ] || { echo "Couldn't read PDFium's build and sums from utilities/lib/pdfium.sh." >&2; return 1; }
        extra_src="
source_x86_64=(\"pdfium-$pb-x64.tgz::https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/$pb/pdfium-linux-x64.tgz\")
sha256sums_x86_64=('$px')
source_aarch64=(\"pdfium-$pb-arm64.tgz::https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/$pb/pdfium-linux-arm64.tgz\")
sha256sums_aarch64=('$pa')
noextract=(\"pdfium-$pb-x64.tgz\" \"pdfium-$pb-arm64.tgz\")"
        bundle="
  mkdir -p \"\$srcdir/pdfium\"
  tar -C \"\$srcdir/pdfium\" -xzf \"\$srcdir\"/pdfium-$pb-*.tgz
  install -Dm755 \"\$srcdir/pdfium/lib/libpdfium.so\" -t \"\$pkgdir/usr/lib/$BIN\"
  install -Dm644 \"\$srcdir/pdfium/LICENSE\" \"\$pkgdir/usr/share/licenses/\$pkgname/pdfium/pdfium-binaries.txt\"
  install -Dm644 \"\$srcdir\"/pdfium/licenses/* -t \"\$pkgdir/usr/share/licenses/\$pkgname/pdfium\""
    fi
    dir=packaging/arch/$DIST_NAME
    mkdir -p "$dir"
    if [ -n "$LAUNCHER" ]; then
        desktop="  install -Dm644 $APP/data/$DESKTOP -t \"\$pkgdir/usr/share/applications\""
    else
        desktop="  # A program for the terminal, so no launcher entry."
    fi
    # The Modern icon is the system one; a source from before it was drawn has only the Retro one.
    icons="  icon=$APP/data/$DIST_NAME-modern.svg
  [ -f \"\$icon\" ] || icon=$APP/data/$DIST_NAME.svg
  install -Dm644 \"\$icon\" \"\$pkgdir/usr/share/icons/hicolor/scalable/apps/$DIST_NAME.svg\""
    [ "$APP_ID" = files ] && icons="  mkdir -p \"\$pkgdir/usr/share/icons\"
  cp -a $APP/data/icons/hicolor \"\$pkgdir/usr/share/icons/\""
    # Plugins that come with the program (Rivet Shell), where the shell looks.
    plugins=
    if [ -d "$APP/data/plugins" ]; then
        plugins="  mkdir -p \"\$pkgdir/usr/share/rivet-shell/plugins\"
  cp -a $APP/data/plugins/. \"\$pkgdir/usr/share/rivet-shell/plugins/\""
    fi
    {
        echo "# Maintainer: ulinaaron <2819298+ulinaaron@users.noreply.github.com>"
        echo "# Written by utilities/rivet-dev arch-pkgbuild $APP_ID from utilities/lib/arch.sh: change it there."
        echo "pkgname=$DIST_NAME"
        echo "pkgver=$ver"
        echo "pkgrel=1"
        echo "pkgdesc='$DESC'"
        echo "arch=('x86_64' 'aarch64')"
        echo "url='https://github.com/rivetsoft/apps'"
        echo "license=('MIT OR Apache-2.0')"
        echo "depends=($DEPS)"
        echo "makedepends=('cargo')"
        [ -z "$OPTDEPS" ] || echo "optdepends=($OPTDEPS)"
        [ -z "$CONFLICTS" ] || echo "conflicts=($CONFLICTS)"
        [ -z "$REPLACES" ] || echo "replaces=($REPLACES)"
        echo "options=('!lto')"
        echo "_tag=$tag"
        echo "_dir=$top"
        cat <<EOF
source=("\$pkgname-\$pkgver.tar.gz::https://github.com/rivetsoft/apps/archive/refs/tags/\$_tag.tar.gz")
sha256sums=('$sum')$extra_src

prepare() {
  cd "\$_dir"
  # The archive's files keep their commit times, and cargo tells this release's crates from
  # another's built in a shared target folder (arch-repo) by those times alone: make them new.
  find . -type f -exec touch {} +
  export RUSTUP_TOOLCHAIN=stable
  cargo fetch --locked --target "\$(rustc -vV | sed -n 's/host: //p')"
}

build() {
  cd "\$_dir"
  export RUSTUP_TOOLCHAIN=stable
  # arch-repo shares one target folder between the packages; on its own, each builds in its own.
  export CARGO_TARGET_DIR="\${CARGO_TARGET_DIR:-target}"
  cargo build --frozen --release -p $PKG
}

package() {
  cd "\$_dir"
  install -Dm755 "\${CARGO_TARGET_DIR:-target}/release/$BIN" "\$pkgdir/usr/bin/$BIN"
$desktop
$icons
$plugins$bundle
  install -Dm644 $APP/README.md $APP/CHANGELOG.md -t "\$pkgdir/usr/share/doc/\$pkgname"
  install -Dm644 LICENSE-MIT LICENSE-APACHE -t "\$pkgdir/usr/share/licenses/\$pkgname"
}
EOF
    } > "$dir/PKGBUILD"
    # The package under the name it had before goes, now this one replaces it.
    [ -z "$OLD_NAME" ] || rm -rf "packaging/arch/$OLD_NAME"
    echo "$dir/PKGBUILD: $DIST_NAME $ver"
}

build_repo() {
    command -v makepkg >/dev/null && command -v repo-add >/dev/null && command -v cargo >/dev/null || {
        echo "arch-repo needs makepkg and repo-add (pacman), and the base-devel and rust packages." >&2
        exit 1
    }
    mkdir -p "$OUT/build" "$OUT/sources" "$OUT/target"
    out=$(cd "$OUT" && pwd)
    sign= repo_sign= keep=
    if [ -n "${GPGKEY:-}" ]; then
        sign="--sign --key $GPGKEY"
        repo_sign="--sign --key $GPGKEY --verify"
    fi
    # One target folder for every package, so the crates they share are built once.
    export CARGO_TARGET_DIR="$out/target"
    export PKGDEST="$out" SRCDEST="$out/sources"
    for a in "$@"; do
        app_select "$a"
        refuse_held
        # A renamed app's package keeps its old name until a release under the new one
        # (Rivet Manager's is rivet-welcome until then).
        name=$DIST_NAME
        [ -f "packaging/arch/$name/PKGBUILD" ] || [ -z "$OLD_NAME" ] || name=$OLD_NAME
        [ -f "packaging/arch/$name/PKGBUILD" ] || { echo "No packaging/arch/$name/PKGBUILD: run utilities/rivet-dev arch-pkgbuild $APP_ID." >&2; exit 1; }
        keep="$keep $name"
        rm -rf "$out/build/$name"
        mkdir -p "$out/build/$name"
        cp "packaging/arch/$name/PKGBUILD" "$out/build/$name/"
        # packaging/arch/makepkg.conf: built for every x86-64 computer, not only this one.
        conf="$ROOT/packaging/arch/makepkg.conf"
        pkg=$(cd "$out/build/$name" && makepkg --config "$conf" --packagelist)
        # Another version of this package (the one the published repository had) gives way.
        for old in "$out/$name"-[0-9]*.pkg.tar.zst; do
            if [ -e "$old" ] && [ "$old" != "$pkg" ]; then rm -f "$old" "$old.sig"; fi
        done
        if [ -f "$pkg" ]; then
            echo "$(basename "$pkg") is already built."
            continue
        fi
        echo "Building $name…"
        # --syncdeps: pacman installs what the package needs to build and run (asking for sudo),
        # so a library the build links, such as libxkbcommon, is never missing.
        (cd "$out/build/$name" && makepkg --config "$conf" --syncdeps --noconfirm $sign)
    done
    # Building every app: a package that isn't one of them any more (rivet-welcome) goes.
    if [ -n "${PRUNE:-}" ]; then
        for p in "$out"/*.pkg.tar.zst; do
            [ -e "$p" ] || continue
            n=$(basename "$p" | sed -E 's/-[^-]+-[^-]+-[^-]+\.pkg\.tar\.zst$//')
            case " $keep " in *" $n "*) ;; *) echo "Dropping $(basename "$p"): not a released app now."; rm -f "$p" "$p.sig" ;; esac
        done
    fi
    # Every package is signed again, so the ones built under an earlier key get the current one.
    if [ -n "$sign" ]; then
        for p in "$out"/*.pkg.tar.zst; do
            [ -e "$p" ] && gpg --batch --yes --detach-sign --no-armor -u "$GPGKEY" -o "$p.sig" "$p"
        done
    fi
    rm -f "$out/$REPO_NAME".db* "$out/$REPO_NAME".files*
    repo-add -q $repo_sign "$out/$REPO_NAME.db.tar.gz" "$out"/*.pkg.tar.zst
    # repo-add links rivet.db to rivet.db.tar.gz (and the same for .sig). A release can't hold a
    # link, so these are copies.
    for f in db files; do
        rm "$out/$REPO_NAME.$f"
        cp "$out/$REPO_NAME.$f.tar.gz" "$out/$REPO_NAME.$f"
        if [ -n "$repo_sign" ]; then
            rm "$out/$REPO_NAME.$f.sig"
            cp "$out/$REPO_NAME.$f.tar.gz.sig" "$out/$REPO_NAME.$f.sig"
        fi
    done
    echo
    echo "The $REPO_NAME repository is in $OUT/, every file ready to be a release asset:"
    (cd "$out" && ls -1 "$REPO_NAME".db* "$REPO_NAME".files* ./*.pkg.tar.zst* | sed 's#^\./##; s/^/  /')
    echo "To try it, add a [$REPO_NAME] section with Server = file://$out (docs/arch.md)."
}

cmd=${1:-}
[ $# -gt 0 ] && shift
if [ $# -eq 0 ] || [ "$1" = all ]; then
    PRUNE=1
    set -- $(released_apps)
fi
case "$cmd" in
    pkgbuild)
        git fetch -q --tags origin 2>/dev/null || echo "Couldn't fetch tags from GitHub; using the ones here." >&2
        for a in "$@"; do (write_pkgbuild "$a"); done ;;
    repo) build_repo "$@" ;;
    *) echo "usage: utilities/lib/arch.sh pkgbuild|repo [APP… | all]" >&2; exit 2 ;;
esac
