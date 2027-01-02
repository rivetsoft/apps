#!/bin/sh
# Arch Linux packages for the released apps, and a pacman repository made from them.
#
#   utilities/rivet-dev arch-pkgbuild [APP… | all]   packaging/arch/<dist>/PKGBUILD at the app's last release
#   utilities/rivet-dev arch-repo [APP… | all]       build those into a pacman repository in dist/arch/
#
# Beside the apps, the repository has packages that aren't apps (EXTRAS): Rivet's wallpapers, its
# signing key and rivet-desktop, which brings the whole desktop. Their PKGBUILDs are written by
# hand and built from the files beside them, so "all" builds them too and arch-pkgbuild leaves
# them alone. Raise their pkgver to publish a change.
#
# Each PKGBUILD builds the program from GitHub's source archive of the app's release tag, checked
# against its sha256. They're written from the table below and the names in apps.sh, so change
# them here and run arch-pkgbuild again rather than editing one by hand. Held apps are left out.
# With GPGKEY set (a key in gpg's keyring), arch-repo signs every package and the database; the
# Arch repository workflow does that, and publishes the result on the release tagged "arch".
# With REBUILD set, arch-repo builds the named packages again even when they're in dist/arch.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
. utilities/lib/apps.sh
REPO_NAME=rivet
OUT=dist/arch
EXTRAS="rivet-keyring rivet-wallpapers rivet-desktop"

is_extra() {
    case " $EXTRAS " in *" $1 "*) return 0 ;; esac
    return 1
}

# rivet-desktop has to bring every released app that isn't held, Rivet Manager included (it
# updates the system there, docs/system-updates.md), and nothing that isn't one; and the defaults its rivetsoft-mimeapps.list sets have
# to be types each app's desktop file says it opens. It may name an app no longer held that
# hasn't had its first release yet: DESKTOP_WAITS then names it, and the repository keeps the
# rivet-desktop it has until that release, whose run builds both, so it never depends on a
# package the repository doesn't have.
check_desktop() {
    desk=packaging/arch/rivet-desktop
    have=$(bash -c '. "$1"; printf "%s\n" "${depends[@]}"' sh "$desk/PKGBUILD")
    bad=
    DESKTOP_WAITS=
    want=
    for a in $(released_apps); do
        pk=$(app_select "$a" && package_name packaging/arch)
        want="$want $pk $(app_select "$a" && echo "$OLD_NAME")"
        (app_select "$a" && brings_package "$have" "$pk") || { echo "$desk/PKGBUILD doesn't depend on $pk, a released app." >&2; bad=1; }
    done
    for pk in $have; do
        case " $want " in *" $pk "*) continue ;; esac
        if first_release_pending "$pk"; then
            DESKTOP_WAITS="$DESKTOP_WAITS $pk"
        elif is_app "$pk"; then
            echo "$desk/PKGBUILD depends on $pk, which isn't a released app it should bring." >&2
            bad=1
        fi
    done
    DESKTOP_WAITS=${DESKTOP_WAITS# }
    sed -n 's/^\([^#[][^=]*\)=\(.*\)\.desktop;$/\1 \2/p' "$desk/rivetsoft-mimeapps.list" | while read -r type app; do
        f=$(app_select "$app" && echo "$APP/data/$DESKTOP")
        grep -q "^MimeType=\(.*;\)\?$type;" "$f" || { echo "$desk/rivetsoft-mimeapps.list opens $type with $app, but $f doesn't list it in MimeType." >&2; echo bad; }
    done | grep -q bad && bad=1
    [ -z "$bad" ]
}

# Whether the package is an app that isn't held and has no release yet.
first_release_pending() {
    for a in $ALL_APPS; do
        if (app_select "$a" && [ "$DIST_NAME" = "$1" ] && [ -z "$HOLD" ] && [ -z "$(package_home)" ] && ! has_release); then return 0; fi
    done
    return 1
}

# Every app arch-pkgbuild and arch-repo take for "all": released (a release tag, under its name
# now or the one before) and not held. An app that has just stopped being held has no tag until
# its first release, so it waits until then. Rivet Icons and Rivet Cursors have releases of their
# own, but their Arch packages are the second package of Rivet Shell's and Softcore's, so they
# come with those and aren't apps here.
released_apps() {
    for a in $ALL_APPS; do
        if (app_select "$a" && [ -z "$HOLD" ] && [ -z "$(package_home)" ] && has_release); then echo "$a"; fi
    done
}

# The app whose PKGBUILD makes the selected app's package, when it isn't its own.
package_home() {
    case "$APP_ID" in
        icons) echo shell ;;
        cursors) echo softcore ;;
    esac
}

# The apps named, with Rivet Icons and Rivet Cursors as the apps whose packages make theirs, each once.
package_apps() {
    seen=
    for a in "$@"; do
        if ! is_extra "$a"; then
            home=$(app_select "$a" && package_home)
            [ -z "$home" ] || a=$home
        fi
        case " $seen " in *" $a "*) continue ;; esac
        seen="$seen $a"
        echo "$a"
    done
}

has_release() {
    [ -n "$(git tag -l "$TAG_PREFIX[0-9]*" | head -n 1)" ] || { [ -n "$OLD_NAME" ] && [ -n "$(git tag -l "$OLD_NAME-v[0-9]*" | head -n 1)" ]; }
}

# What each package says about itself and needs beyond the window libraries. The window
# libraries are loaded at run time (winit, glutin), so ldd doesn't show them; they're listed here.
WINDOW_DEPS="'libgcc' 'glibc' 'hicolor-icon-theme' 'libglvnd' 'libxkbcommon' 'libxkbcommon-x11' 'libxcb' 'libx11' 'libxcursor' 'libxi' 'libxrandr' 'wayland' 'fontconfig'"
app_meta() {
    # The description is the app's short, from [package.metadata.rivet.copy], as rivet-build copy words it for a package.
    DESC=$(python3 "$ROOT/utilities/lib/rivet_copy.py" get "$APP_ID" package 2>/dev/null) || DESC=
    DEPS=$WINDOW_DEPS OPTDEPS= CONFLICTS= REPLACES= MAKEDEPS= PROVIDES=
    case "$APP_ID" in
        files)
            OPTDEPS="'ffmpeg: video previews and converting video and audio' 'udisks2: mount drives from the sidebar'"
            CONFLICTS="'rivet-files-bin'" ;;
        notes)
            OPTDEPS="'hunspell-en_us: spell checking in English (or another hunspell dictionary)'" ;;
        edit | terminal) ;;
        ftp)
            DEPS="$DEPS 'openssh'" ;;
        snip)
            OPTDEPS="'grim: take screenshots on Sway, Hyprland and other wlroots compositors' 'wl-clipboard: copy the picture'" ;;
        shell)
            # It links libxkbcommon (found with pkg-config when building) and PAM (the lock screen).
            DEPS="$DEPS 'pam'"
            OPTDEPS="'matugen: desktop colors from the wallpaper' 'wl-clipboard: copy from the launcher and notifications' 'playerctl: music controls' 'wireplumber: volume' 'libpulse: choosing sound devices' 'upower: how long the battery lasts' 'networkmanager: Wi-Fi in quick settings' 'bluez: Bluetooth in quick settings, with bluez-utils' 'bluez-utils: Bluetooth in quick settings' 'power-profiles-daemon: power modes in quick settings' 'polkit: password prompts for apps that need administrator rights'" ;;
        vice)
            DEPS="$DEPS 'libarchive' 'tar' 'unzip' 'zip'" ;;
        calendar)
            DEPS="$DEPS 'curl'" ;;
        color)
            OPTDEPS="'grim: pick on Sway, Hyprland and other wlroots compositors' 'slurp: choose the point to pick with grim' 'hyprpicker: pick on Hyprland' 'wl-clipboard: copy the color'" ;;
        fetch)
            DEPS="'libgcc' 'glibc' 'hicolor-icon-theme'" ;;
        tui)
            DEPS="'libgcc' 'glibc' 'hicolor-icon-theme' 'curl' 'tar' 'coreutils'"
            OPTDEPS="'git: build apps from source' 'rust: build apps from source'"
            # It was the rivetctl package, which an upgrade swaps for this one.
            CONFLICTS="'rivetctl'" REPLACES="'rivetctl'" PROVIDES="'rivetctl'" ;;
        build)
            # A tool for developers, with no public words of its own (docs/copy.md).
            DESC="Make, run, check, picture, bundle and release Rivetsoft apps"
            DEPS="'libgcc' 'glibc' 'hicolor-icon-theme' 'git'"
            OPTDEPS="'rust: build and run the apps' 'curl: fetch PDFium for apps that bundle it' 'squashfs-tools: bundle AppImages' 'github-cli: ship and publish releases'"
            # It was the rivet-cli package, which an upgrade swaps for this one. Rivet Files'
            # package had the program /usr/bin/rivet before 0.14.0, which this one links to itself.
            CONFLICTS="'rivet-cli' 'rivet-files<0.14.0'" REPLACES="'rivet-cli'" PROVIDES="'rivet-cli'" ;;
        reader) ;;
        cinema)
            # It plays through libmpv, opened at run time, which Arch's mpv package has. mpv brings
            # ffmpeg, which draws the seek bar's frames.
            DEPS="$DEPS 'mpv'" ;;
        longshot)
            OPTDEPS="'libheif: HEIC, HEIF and AVIF pictures' 'libjxl: JPEG XL pictures' 'imagemagick: HEIC, AVIF and JPEG XL pictures without libheif or libjxl' 'ffmpeg: HEIC and AVIF pictures without libheif'" ;;
        softcore)
            # What the compositor links (smithay, libpipewire, EGL through libglvnd). libdisplay-info
            # is the system's here, not linked in as the release archive's is. PipeWire's
            # bindings are made with bindgen, which needs clang.
            DEPS="'libgcc' 'glibc' 'hicolor-icon-theme' 'libglvnd' 'libxkbcommon' 'wayland' 'fontconfig' 'seatd' 'libinput' 'systemd-libs' 'mesa' 'libdisplay-info' 'libpipewire'"
            MAKEDEPS="'clang'"
            OPTDEPS="'rivet-shell: the panel, dock, launcher and lock screen it starts' 'pipewire: screen sharing' 'xwayland-satellite: X11 programs' 'xdg-desktop-portal: screen sharing, screenshots and the file picker in apps' 'rivet-files: the file picker apps open and save with'" ;;
        greeter)
            # greetd runs it as its greeter account, which greetd's package makes.
            DEPS="$DEPS 'greetd'"
            OPTDEPS="'cage: a compositor to show the login screen in' 'softcore: a compositor to show the login screen in' 'sway: a compositor to show the login screen in'" ;;
        lockbox)
            # A daemon with no window, and its PAM module. It answers as the Secret Service, as
            # GNOME Keyring does, but takes the name only when nothing else has it, so no conflicts.
            DEPS="'libgcc' 'glibc' 'pam' 'dbus'"
            PROVIDES="'org.freedesktop.secrets'"
            OPTDEPS="'xdg-desktop-portal: secrets for Flatpak apps'" ;;
        manager)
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
    # Plugins that come with the program, as that release had them: the tree here may be newer.
    has_plugins=$(tar -tzf "$tmp/src.tar.gz" | grep -c "^$top/$APP/data/plugins/") || true
    # A Softcore tag with the rivet-cursors program makes a second package, rivet-cursors:
    # Rivet's cursor themes for every desktop (docs/cursors.md).
    has_cursors=0
    if [ "$APP_ID" = softcore ]; then
        has_cursors=$(tar -tzf "$tmp/src.tar.gz" | grep -c "^$top/crates/rivet-cursor/src/main.rs$") || true
        [ "$has_cursors" -eq 0 ] || OPTDEPS="$OPTDEPS 'rivet-cursors: the same cursors in GTK 3 and X11 programs'"
    fi
    # A Rivet Shell tag with the rivet-icons program makes a second package, rivet-icons: the
    # dynamic icon theme's program for desktops without the shell (docs/dynamic-icons.md). The
    # shell has the theme built in, so it doesn't depend on it.
    has_icons=0
    if [ "$APP_ID" = shell ]; then
        has_icons=$(tar -tzf "$tmp/src.tar.gz" | grep -c "^$top/crates/rivet-icons/src/main.rs$") || true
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
    elif [ "$APP_ID" = softcore ] || [ "$APP_ID" = greeter ]; then
        desktop="  # Started by the login screen, so no launcher entry."
    elif [ "$APP_ID" = lockbox ]; then
        desktop="  # Started with the session, so no launcher entry."
    else
        desktop="  # A program for the terminal, so no launcher entry."
    fi
    # The Modern icon is the system one; a source from before it was drawn has only the Retro one.
    icons="  icon=$APP/data/$DIST_NAME-modern.svg
  [ -f \"\$icon\" ] || icon=$APP/data/$DIST_NAME.svg
  install -Dm644 \"\$icon\" \"\$pkgdir/usr/share/icons/hicolor/scalable/apps/$DIST_NAME.svg\""
    [ "$APP_ID" = files ] && icons="  mkdir -p \"\$pkgdir/usr/share/icons\"
  cp -a $APP/data/icons/hicolor \"\$pkgdir/usr/share/icons/\""
    # Plugins that come with the program (Rivet Shell), where the shell looks. Rivet Files' are
    # built into it.
    plugins=
    if [ "$APP_ID" = shell ] && [ "$has_plugins" -gt 0 ]; then
        plugins="  mkdir -p \"\$pkgdir/usr/share/rivet-shell/plugins\"
  cp -a $APP/data/plugins/. \"\$pkgdir/usr/share/rivet-shell/plugins/\""
    fi
    # What installing for everyone puts in place beside the program, the pacman way. Softcore:
    # what `softcore install --system` writes, in /usr, except its entry on the login screen,
    # which is the second package, softcore-session (write_softcore_session_package): rivet-desktop
    # depends on Softcore and lists the Rivetsoft session instead, so only Softcore on its own
    # puts "Softcore" there. Rivet Greeter: the
    # folder `rivet-greeter --setup` makes, through systemd-tmpfiles, and greetd's settings as a
    # note (rivet-greeter.install), since a package never changes /etc/greetd/config.toml.
    system= install=
    # The command under the name it had before (rivetctl, rivet), for a transition: a link to
    # the program, which says its new name when it's run that way.
    [ -z "$OLD_BIN" ] || system="
  ln -s $BIN \"\$pkgdir/usr/bin/$OLD_BIN\""
    case "$APP_ID" in
        softcore)
            system="
  install -Dm644 $APP/data/softcore-session.target -t \"\$pkgdir/usr/lib/systemd/user\"
  install -Dm644 $APP/data/softcore.portal -t \"\$pkgdir/usr/share/xdg-desktop-portal/portals\"
  install -Dm644 $APP/data/softcore-portals.conf -t \"\$pkgdir/usr/share/xdg-desktop-portal\"
  install -Dm644 $APP/docs/manual.md -t \"\$pkgdir/usr/share/doc/\$pkgname\"" ;;
        # Rivet Files: its file picker as the desktop portal's (rivet-files --portal), for
        # everyone, so the first Open window is Rivet's before Files has run. A release from
        # before these files has none to install.
        files)
            system="
  if [ -f $APP/data/rivet.portal ]; then
    install -Dm644 $APP/data/rivet.portal -t \"\$pkgdir/usr/share/xdg-desktop-portal/portals\"
    install -Dm644 $APP/data/org.freedesktop.impl.portal.desktop.rivet.service -t \"\$pkgdir/usr/share/dbus-1/services\"
  fi" ;;
        lockbox)
            # The PAM module where pam_unix.so is, the user unit with Softcore's session wanting
            # it (the link a package ships, since none enables user units), D-Bus activation and
            # the Secret portal's file. The PAM lines are the person's to add (rivet-lockbox.install).
            install=$DIST_NAME.install
            system="
  install -Dm755 \"\${CARGO_TARGET_DIR:-target}/release/libpam_rivet_lockbox.so\" \"\$pkgdir/usr/lib/security/pam_rivet_lockbox.so\"
  install -Dm644 $APP/data/rivet-lockbox.service -t \"\$pkgdir/usr/lib/systemd/user\"
  install -dm755 \"\$pkgdir/usr/lib/systemd/user/softcore-session.target.wants\"
  ln -s ../rivet-lockbox.service \"\$pkgdir/usr/lib/systemd/user/softcore-session.target.wants/rivet-lockbox.service\"
  install -Dm644 $APP/data/org.rivetsoft.Lockbox1.service -t \"\$pkgdir/usr/share/dbus-1/services\"
  install -Dm644 $APP/data/rivet-lockbox.portal -t \"\$pkgdir/usr/share/xdg-desktop-portal/portals\"
  install -Dm644 docs/keyring.md -t \"\$pkgdir/usr/share/doc/\$pkgname\"" ;;
        # Rivet Shell: its desktop portal backend (src/portal), which the session bus starts. A
        # release from before it had one has no files for it.
        shell)
            system="
  if [ -f $APP/data/rivet-shell.portal ]; then
    install -Dm644 $APP/data/rivet-shell.portal -t \"\$pkgdir/usr/share/xdg-desktop-portal/portals\"
    install -Dm644 $APP/data/org.freedesktop.impl.portal.desktop.rivetshell.service -t \"\$pkgdir/usr/share/dbus-1/services\"
  fi" ;;
        greeter)
            install=$DIST_NAME.install
            system="
  install -dm755 \"\$pkgdir/usr/lib/tmpfiles.d\"
  printf '%s\\n' 'd /var/lib/rivet-greeter 1777 root root -' 'd /var/lib/rivet-greeter/.chosen 0755 greeter greeter -' > \"\$pkgdir/usr/lib/tmpfiles.d/rivet-greeter.conf\"" ;;
    esac
    {
        echo "# Maintainer: ulinaaron <2819298+ulinaaron@users.noreply.github.com>"
        echo "# Written by utilities/rivet-dev arch-pkgbuild $APP_ID from utilities/lib/arch.sh: change it there."
        if [ "$APP_ID" = softcore ]; then
            echo "pkgbase=$DIST_NAME"
            if [ "$has_cursors" -gt 0 ]; then
                echo "pkgname=('$DIST_NAME' 'softcore-session' 'rivet-cursors')"
            else
                echo "pkgname=('$DIST_NAME' 'softcore-session')"
            fi
        elif [ "$has_icons" -gt 0 ]; then
            echo "pkgbase=$DIST_NAME"
            echo "pkgname=('$DIST_NAME' 'rivet-icons')"
        else
            echo "pkgname=$DIST_NAME"
        fi
        echo "pkgver=$ver"
        echo "pkgrel=1"
        # In single quotes, or double ones when it has an apostrophe (rivet-build copy writes it the same).
        case "$DESC" in
            *"'"*) echo "pkgdesc=\"$(printf '%s' "$DESC" | sed 's/[\\"$`]/\\&/g')\"" ;;
            *) echo "pkgdesc='$DESC'" ;;
        esac
        echo "arch=('x86_64' 'aarch64')"
        echo "url='https://github.com/rivetsoft/apps'"
        echo "license=('MIT OR Apache-2.0')"
        echo "depends=($DEPS)"
        echo "makedepends=('cargo'${MAKEDEPS:+ $MAKEDEPS})"
        [ -z "$OPTDEPS" ] || echo "optdepends=($OPTDEPS)"
        [ -z "$CONFLICTS" ] || echo "conflicts=($CONFLICTS)"
        [ -z "$REPLACES" ] || echo "replaces=($REPLACES)"
        [ -z "$PROVIDES" ] || echo "provides=($PROVIDES)"
        echo "options=('!lto')"
        [ -z "$install" ] || echo "install=$install"
        echo "_tag=$tag"
        echo "_dir=$top"
        src_name='$pkgname' also_build= package_fn=package own_install=
        [ "$APP_ID" != lockbox ] || also_build=' -p pam-rivet-lockbox'
        if [ "$APP_ID" = softcore ]; then
            # Its note belongs to softcore alone, not to the other packages it makes.
            src_name='$pkgbase' package_fn=package_$DIST_NAME own_install="
  install=$DIST_NAME.install"
            [ "$has_cursors" -eq 0 ] || also_build=' -p rivet-cursor'
        elif [ "$has_icons" -gt 0 ]; then
            src_name='$pkgbase' also_build=' -p rivet-icons' package_fn=package_$DIST_NAME
        fi
        cat <<EOF
source=("$src_name-\$pkgver.tar.gz::https://github.com/rivetsoft/apps/archive/refs/tags/\$_tag.tar.gz")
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
  cargo build --frozen --release -p $PKG$also_build
}

$package_fn() {$own_install
  cd "\$_dir"
  install -Dm755 "\${CARGO_TARGET_DIR:-target}/release/$BIN" "\$pkgdir/usr/bin/$BIN"
$desktop
$icons
$plugins$bundle$system
  install -Dm644 $APP/README.md $APP/CHANGELOG.md -t "\$pkgdir/usr/share/doc/\$pkgname"
  install -Dm644 LICENSE-MIT LICENSE-APACHE -t "\$pkgdir/usr/share/licenses/\$pkgname"
}
EOF
        [ "$APP_ID" != softcore ] || write_softcore_session_package
        [ "$has_cursors" -eq 0 ] || write_cursors_package
        [ "$has_icons" -eq 0 ] || write_icons_package
    } > "$dir/PKGBUILD"
    [ "$APP_ID" != softcore ] || write_softcore_install > "$dir/$DIST_NAME.install"
    [ "$APP_ID" != greeter ] || write_greeter_install > "$dir/$install"
    [ "$APP_ID" != lockbox ] || write_lockbox_install > "$dir/$install"
    # The package under the name it had before goes, now this one replaces it.
    [ -z "$OLD_NAME" ] || rm -rf "packaging/arch/$OLD_NAME"
    echo "$dir/PKGBUILD: $DIST_NAME $ver"
}

# The package that puts Softcore on the login screen, for Softcore on its own: the entry and the
# launcher it starts, which runs the Softcore Rivet Manager keeps in ~/.local/bin when there is
# one, else this one. Without the X-Rivet-Welcome line, Rivet Manager leaves the entry to pacman.
# rivet-desktop doesn't depend on it: the desktop's entry is Rivetsoft's.
write_softcore_session_package() {
    cat <<'EOF'

package_softcore-session() {
  pkgdesc='Softcore on the login screen, for Softcore on its own (rivet-desktop lists Rivetsoft)'
  arch=('any')
  depends=("softcore=$pkgver-$pkgrel")
  optdepends=()
  cd "$_dir"
  sed '/^# Written by /d' apps/softcore/data/softcore-session > "$srcdir/softcore-session"
  install -Dm755 "$srcdir/softcore-session" "$pkgdir/usr/bin/softcore-session"
  sed -e 's#/usr/local/bin/softcore-session#/usr/bin/softcore-session#' -e '/^X-Rivet-Welcome=/d' apps/softcore/data/softcore-session.desktop > "$srcdir/softcore.desktop"
  install -Dm644 "$srcdir/softcore.desktop" "$pkgdir/usr/share/wayland-sessions/softcore.desktop"
  install -Dm644 LICENSE-MIT LICENSE-APACHE -t "$pkgdir/usr/share/licenses/$pkgname"
}
EOF
}

# Said by pacman when Softcore is updated from a package that had its login screen entry: the
# entry is softcore-session's now, which nothing installs by itself. The Rivetsoft desktop lists
# Rivetsoft instead, so only Softcore on its own is told.
write_softcore_install() {
    cat <<'EOF'
# Written by utilities/rivet-dev arch-pkgbuild softcore from utilities/lib/arch.sh: change it there.
pre_upgrade() {
  if pacman -Qqo /usr/share/wayland-sessions/softcore.desktop 2>/dev/null | grep -qx softcore \
    && ! pacman -Qq rivet-desktop >/dev/null 2>&1 && ! pacman -Qq softcore-session >/dev/null 2>&1; then
    cat <<'NOTE'
Softcore's entry on the login screen is in its own package now. To keep signing in to Softcore:

  sudo pacman -S softcore-session
NOTE
  fi
}
EOF
}

# The second package a Softcore tag with rivet-cursors makes: the program, and Rivet's four
# cursor themes it writes in /usr/share/icons, where every desktop and Xcursor look.
write_cursors_package() {
    cat <<'EOF'

package_rivet-cursors() {
  pkgdesc="Rivetsoft's Modern, Retro, Glass and Aged Beige cursor themes for any desktop (Xcursor and hyprcursor)"
  depends=('libgcc' 'glibc')
  optdepends=()
  cd "$_dir"
  install -Dm755 "${CARGO_TARGET_DIR:-target}/release/rivet-cursors" "$pkgdir/usr/bin/rivet-cursors"
  "${CARGO_TARGET_DIR:-target}/release/rivet-cursors" install --to "$pkgdir/usr/share/icons"
  install -Dm644 docs/cursors.md -t "$pkgdir/usr/share/doc/$pkgname"
  install -Dm644 LICENSE-MIT LICENSE-APACHE -t "$pkgdir/usr/share/licenses/$pkgname"
}
EOF
}

# The second package a Rivet Shell tag with rivet-icons makes: the program alone. The theme is
# drawn on each computer, from its apps and colors, so nothing goes in /usr/share/icons.
write_icons_package() {
    cat <<'EOF'

package_rivet-icons() {
  pkgdesc="Rivetsoft's dynamic icons: your apps on matching tiles, in your desktop's colors, for any desktop"
  depends=('libgcc' 'glibc')
  optdepends=()
  cd "$_dir"
  install -Dm755 "${CARGO_TARGET_DIR:-target}/release/rivet-icons" "$pkgdir/usr/bin/rivet-icons"
  install -Dm644 docs/dynamic-icons.md -t "$pkgdir/usr/share/doc/$pkgname"
  install -Dm644 LICENSE-MIT LICENSE-APACHE -t "$pkgdir/usr/share/licenses/$pkgname"
}
EOF
}

# Said by pacman when Rivet Lockbox is installed: the PAM files are the system's own, so the
# package only says which lines unlock the keyring at login.
write_lockbox_install() {
    cat <<'EOF'
# Written by utilities/rivet-dev arch-pkgbuild lockbox from utilities/lib/arch.sh: change it there.
post_install() {
  cat <<'NOTE'
Rivet Lockbox starts with a Softcore session; on another desktop, run
  systemctl --user enable --now rivet-lockbox
To unlock it with your login password, add these lines to the end of /etc/pam.d/greetd (or the
file for your login screen), and the last one to /etc/pam.d/passwd too:
  -auth      optional  pam_rivet_lockbox.so
  -session   optional  pam_rivet_lockbox.so
  -password  optional  pam_rivet_lockbox.so
NOTE
}

pre_remove() {
  if grep -qs pam_rivet_lockbox /etc/pam.d/*; then
    echo "Some files in /etc/pam.d still name pam_rivet_lockbox.so. The lines start with -, so logins work without it, but take them out too."
  fi
}
EOF
}

# Said by pacman when Rivet Greeter is installed or removed: greetd's settings are the
# person's own, so the package only says what to change.
write_greeter_install() {
    cat <<'EOF'
# Written by utilities/rivet-dev arch-pkgbuild greeter from utilities/lib/arch.sh: change it there.
post_install() {
  cat <<'NOTE'
To make Rivet Greeter your login screen, set greetd's default session in
/etc/greetd/config.toml, with a compositor to show it in:

  [default_session]
  command = "cage -s -- rivet-greeter"
  # command = "softcore --greeter rivet-greeter"
  user = "greeter"

Then change your wallpaper (or run rivet-greeter sync). It shows at the next restart.
NOTE
}

pre_remove() {
  if grep -qs '^[^#]*rivet-greeter' /etc/greetd/config.toml; then
    echo "/etc/greetd/config.toml still starts rivet-greeter. Change its default_session's command to another greeter before you restart greetd, or nobody can sign in."
  fi
}
EOF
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
        if is_extra "$a"; then
            name=$a
            if [ "$name" = rivet-desktop ]; then
                check_desktop
                if [ -n "$DESKTOP_WAITS" ]; then
                    echo "rivet-desktop waits for the first release of $DESKTOP_WAITS; the repository keeps the one it has."
                    keep="$keep rivet-desktop"
                    continue
                fi
            fi
        else
            app_select "$a"
            refuse_held
            # A renamed app's package keeps its old name until a release under the new one
            # (Rivet Manager's is rivet-welcome until then).
            name=$DIST_NAME
            [ -f "packaging/arch/$name/PKGBUILD" ] || [ -z "$OLD_NAME" ] || name=$OLD_NAME
        fi
        [ -f "packaging/arch/$name/PKGBUILD" ] || { echo "No packaging/arch/$name/PKGBUILD: run utilities/rivet-dev arch-pkgbuild $APP_ID." >&2; exit 1; }
        rm -rf "$out/build/$name"
        mkdir -p "$out/build/$name"
        cp "packaging/arch/$name"/* "$out/build/$name/"
        # packaging/arch/makepkg.conf: built for every x86-64 computer, not only this one.
        conf="$ROOT/packaging/arch/makepkg.conf"
        # Every package it makes: one, or two for Softcore's (softcore and rivet-cursors) and Rivet
        # Shell's (rivet-shell and rivet-icons).
        pkgs=$(cd "$out/build/$name" && makepkg --config "$conf" --packagelist)
        built=1
        for pkg in $pkgs; do
            n=$(basename "$pkg" | sed -E 's/-[^-]+-[^-]+-[^-]+\.pkg\.tar\.zst$//')
            keep="$keep $n"
            # Another version of this package (the one the published repository had) gives way.
            for old in "$out/$n"-[0-9]*.pkg.tar.zst; do
                if [ -e "$old" ] && [ "$old" != "$pkg" ]; then rm -f "$old" "$old.sig"; fi
            done
            [ -f "$pkg" ] || built=
        done
        if [ -n "$built" ] && [ -z "${REBUILD:-}" ]; then
            echo "$name is already built."
            continue
        fi
        # makepkg won't build a split package while any one of its members is there.
        for pkg in $pkgs; do rm -f "$pkg" "$pkg.sig"; done
        echo "Building $name…"
        # --syncdeps: pacman installs what the package needs to build and run (asking for sudo),
        # so a library the build links, such as libxkbcommon, is never missing. rivet-desktop
        # builds nothing and depends on this repository's packages, which pacman can't find yet.
        deps=--syncdeps
        [ "$name" != rivet-desktop ] || deps=--nodeps
        (cd "$out/build/$name" && makepkg --config "$conf" $deps --noconfirm $sign)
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
    set -- $(released_apps) $EXTRAS
else
    set -- $(package_apps "$@")
fi
case "$cmd" in
    pkgbuild)
        git fetch -q --tags origin 2>/dev/null || echo "Couldn't fetch tags from GitHub; using the ones here." >&2
        for a in "$@"; do
            if is_extra "$a"; then echo "packaging/arch/$a/PKGBUILD is written by hand: raise its pkgver to publish a change."; continue; fi
            (write_pkgbuild "$a")
        done ;;
    check)
        check_desktop
        echo "packaging/arch/rivet-desktop matches the released apps."
        [ -z "$DESKTOP_WAITS" ] || echo "It waits for the first release of $DESKTOP_WAITS before it's built." ;;
    repo) build_repo "$@" ;;
    *) echo "usage: utilities/lib/arch.sh pkgbuild|repo|check [APP… | all]" >&2; exit 2 ;;
esac
