#!/bin/sh
# Fedora packages for the released apps, built on COPR (docs/fedora.md). The same specs build
# the openSUSE Tumbleweed packages on OBS (docs/obs.md): what differs there is behind
# %if 0%{?suse_version}, and utilities/lib/debian.sh reads the plan below for Debian and Ubuntu.
#
#   utilities/rivet-dev fedora-spec [APP… | all]   packaging/fedora/<dist>/<dist>.spec at the app's last release
#   utilities/rivet-dev fedora-srpm SPEC [OUTDIR]   the source RPM for one spec, with every crate it needs
#   utilities/rivet-dev fedora-check                rivetsoft-desktop brings every released app, and nothing else
#
# Each spec builds the program from GitHub's source archive of the app's release tag, whose
# sha256 is in the `sources` file beside it. COPR builds offline, so fedora-srpm puts the crates
# in the source RPM too: it fetches the archive, checks it against `sources`, runs cargo vendor
# on it and packs the result as the spec's second source. Both are named as Debian names a
# source package's tarballs (NAME_VERSION.orig.tar.gz, NAME_VERSION.orig-vendor.tar.xz), so the
# OBS package for an app carries one copy that its spec and its .dsc share. COPR runs fedora-srpm itself, through
# .copr/Makefile, so nothing vendored is kept in the repository.
#
# The specs are written from the table below, the names in apps.sh and each app's
# [package.metadata.rivet] (its short, line and system-deps), so change them here and run
# fedora-spec again rather than editing one by hand. rivetsoft-desktop and rivet-wallpapers are
# written by hand, like their Arch packages, and take their files from packaging/arch. Held apps
# are left out. An app with no release yet gets a spec at the version in its Cargo.toml and the
# tag that release will have; FEDORA_FROM=REF makes fedora-srpm pack that commit instead of
# downloading the tag, to try it before the release (or FEDORA_FROM=FILE, an archive made so).
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
OUT=packaging/fedora
# The oldest Rust the apps build with: their rust-version, which utilities/lib/msrv-check.py
# holds to what their crates need.
RUST_MIN=1.95
EXTRAS="rivet-wallpapers rivetsoft-desktop"

# The windowing libraries every app with a window loads at run time (winit, glutin), so RPM's
# own scan of the program's links doesn't find them.
WINDOW_REQS="hicolor-icon-theme fontconfig libwayland-client libwayland-cursor libwayland-egl libxkbcommon libxkbcommon-x11 libxcb libX11 libXcursor libXi libXrandr libglvnd-egl libglvnd-glx mesa-libEGL"

# openSUSE's name for a package Fedora names in Requires, where the two differ: a library
# loaded at run time by its soname, as RPM names what a program links (rpmlint refuses a library
# package by name), and nothing for hicolor-icon-theme (a branding package there).
suse_name() {
    case "$1" in
        hicolor-icon-theme) ;;
        libwayland-client) echo "libwayland-client.so.0()(64bit)" ;;
        libwayland-cursor) echo "libwayland-cursor.so.0()(64bit)" ;;
        libwayland-egl) echo "libwayland-egl.so.1()(64bit)" ;;
        libxkbcommon) echo "libxkbcommon.so.0()(64bit)" ;;
        libxkbcommon-x11) echo "libxkbcommon-x11.so.0()(64bit)" ;;
        libxcb) echo "libxcb.so.1()(64bit)" ;;
        libX11) echo "libX11.so.6()(64bit)" ;;
        libXcursor) echo "libXcursor.so.1()(64bit)" ;;
        libXi) echo "libXi.so.6()(64bit)" ;;
        libXrandr) echo "libXrandr.so.2()(64bit)" ;;
        libglvnd-egl) echo "libEGL.so.1()(64bit)" ;;
        libglvnd-glx) echo "libGLX.so.0()(64bit)" ;;
        mesa-libEGL) echo "libEGL_mesa.so.0()(64bit)" ;;
        mesa-dri-drivers) echo Mesa-dri ;;
        mpv-libs) echo "libmpv.so.2()(64bit)" ;;
        pipewire-utils) echo pipewire-tools ;;
        dbus) echo dbus-1 ;;
        ffmpeg-free) echo ffmpeg ;;
        hunspell-en-US) echo myspell-en_US ;;
        libheif) echo libheif1 ;;
        libjxl) echo libjxl-tools ;;
        squashfs-tools) echo squashfs ;;
        *) echo "$1" ;;
    esac
}

# Words as spec lines, with openSUSE's names behind %if when any differ.
lines_suse() {
    field=$1
    shift
    suse=
    for w in "$@"; do suse="$suse $(suse_name "$w")"; done
    if [ "$(echo $suse)" = "$*" ]; then
        lines "$field" "$@"
    else
        echo "%if 0%{?suse_version}"
        [ -z "$(echo $suse)" ] || lines "$field" $suse
        echo "%else"
        lines "$field" "$@"
        echo "%endif"
    fi
}

# What a key in an app's system-deps needs to build (BR) or to run (R) on Fedora, from
# rivet-build doctor's table (apps/rivet-build/src/doctor.rs). Linked libraries are found by RPM itself.
system_dep() {
    case "$1" in
        xkbcommon) echo "R libxkbcommon libxkbcommon-x11" ;;
        xkbcommon-dev) echo "BR pkgconfig(xkbcommon)" ;;
        pam-dev) echo "BR pam-devel" ;;
        mpv) echo "R mpv-libs" ;;
        pipewire) echo "R pipewire-utils" ;;
        pipewire-dev) echo "BR pkgconfig(libpipewire-0.3)" ;;
        libseat) echo "BR pkgconfig(libseat)" ;;
        libinput) echo "BR pkgconfig(libinput)" ;;
        libudev) echo "BR pkgconfig(libudev)" ;;
        gbm) echo "BR pkgconfig(gbm)" ;;
        libdrm) echo "BR pkgconfig(libdrm)" ;;
        egl) echo "BR pkgconfig(egl)" ;;
        wayland) echo "BR pkgconfig(wayland-server)" ;;
        libdisplay-info) echo "BR pkgconfig(libdisplay-info)" ;;
        libclang) echo "BR clang-devel" ;;
        # Carried in the package (Rivet Reader's PDFium, below).
        pdfium) ;;
        *) echo "No Fedora package for system-deps key $1 in utilities/lib/fedora.sh." >&2; return 1 ;;
    esac
}

# What each package needs beyond its system-deps, the Fedora way: Requires (REQS), Recommends
# (RECS, installed unless turned off), Suggests (SUGS), Conflicts and Provides.
app_meta() {
    DESC=$(python3 "$ROOT/utilities/lib/rivet_copy.py" get "$APP_ID" package 2>/dev/null) || DESC=
    LINE=$(python3 "$ROOT/utilities/lib/rivet_copy.py" get "$APP_ID" line 2>/dev/null) || LINE=
    REQS=$WINDOW_REQS RECS= SUGS= CONFLICTS= PROVIDES= OBSOLETES= BREQS=
    case "$APP_ID" in
        files)
            SUGS="ffmpeg-free udisks2"
            CONFLICTS="rivet-files-bin" ;;
        notes) SUGS="hunspell-en-US" ;;
        edit | terminal | reader | longshot | calendar | color | snip | cinema | vice | ftp | manager) ;;
        shell)
            SUGS="matugen wl-clipboard playerctl wireplumber pulseaudio-utils upower NetworkManager bluez power-profiles-daemon polkit" ;;
        greeter)
            # greetd runs it as its own account, which Fedora's greetd package makes (greetd).
            REQS="$REQS greetd"
            SUGS="cage softcore sway" ;;
        lockbox)
            # A daemon with no window, and its PAM module. It takes org.freedesktop.secrets only
            # when no other keyring has it, so it conflicts with none.
            REQS="dbus pam"
            PROVIDES="org.freedesktop.secrets"
            SUGS="xdg-desktop-portal" ;;
        softcore)
            REQS="hicolor-icon-theme fontconfig mesa-libEGL mesa-dri-drivers"
            SUGS="rivet-shell pipewire xwayland-satellite xdg-desktop-portal rivet-files" ;;
        fetch) REQS="hicolor-icon-theme" ;;
        tui)
            REQS="hicolor-icon-theme curl tar coreutils"
            SUGS="git-core rust cargo"
            # It was the rivetctl package, which an upgrade swaps for this one.
            OBSOLETES="rivetctl" ;;
        build)
            # A tool for developers, with no public words of its own (docs/copy.md).
            DESC="Make, run, check, picture, bundle and release Rivetsoft apps"
            LINE=$DESC
            REQS="hicolor-icon-theme git-core"
            SUGS="rust cargo curl squashfs-tools gh"
            # It was the rivet-cli package, which an upgrade swaps for this one.
            OBSOLETES="rivet-cli" ;;
        *) echo "No Fedora package details for $TITLE in utilities/lib/fedora.sh." >&2; return 1 ;;
    esac
    case "$APP_ID" in
        ftp) REQS="$REQS openssh-clients" ;;
        vice) REQS="$REQS bsdtar tar unzip zip" ;;
        calendar) REQS="$REQS curl" ;;
        manager) REQS="$REQS curl tar coreutils" ;;
        snip) SUGS="grim wl-clipboard" ;;
        color) SUGS="grim slurp wl-clipboard" ;;
        longshot) SUGS="libheif libjxl ImageMagick ffmpeg-free" ;;
    esac
}

last_tag() {
    git tag -l "$TAG_PREFIX[0-9]*" --sort=-v:refname | head -n 1
}

# A list of words as one spec line per word.
lines() {
    field=$1
    shift
    for w in "$@"; do printf '%-16s%s\n' "$field:" "$w"; done
}

# install MODE SRC DEST: one line of %install, and the file in %files (unless DEST is under a
# folder already listed, given as FILES_SKIP).
INSTALL= FILES=
put() {
    INSTALL="$INSTALL
install -Dpm$1 $2 %{buildroot}$3"
    FILES="$FILES
$3"
}

# What an app's packages are, at its last release tag: the version, the tree at the tag in $src
# (a temporary folder, $tmp), what it builds and runs with, and its %install lines and %files,
# with the second packages a tag makes in $sub. write_spec writes the spec from it, and
# utilities/lib/debian.sh the Debian packaging. PLAN_SKIP is set when there's nothing to package.
plan_app() {
    PLAN_SKIP=
    app_select "$1"
    refuse_held
    app_meta
    tag=$(last_tag)
    if [ -z "$tag" ] && [ -n "$OLD_NAME" ]; then
        echo "$TITLE has no release under its new name yet: no package."
        PLAN_SKIP=1
        return 0
    fi
    pending=
    if [ -z "$tag" ]; then
        # Its first release: the version it will have, and the tag.
        ver=$(sed -n 's/^version = "\(.*\)"/\1/p' "$APP/Cargo.toml" | head -n 1)
        tag=$TAG_PREFIX$ver
        pending=1
    fi
    ver=${tag#"$TAG_PREFIX"}
    top=apps-$tag
    tmp=$(mktemp -d)
    # The tree at the tag, read from git when the tag is here (it's what GitHub archives).
    if [ -z "$pending" ]; then
        url="https://github.com/rivetsoft/apps/archive/refs/tags/$tag.tar.gz"
        curl -fsSL --proto '=https' -o "$tmp/src.tar.gz" "$url"
        sum=$(sha256sum "$tmp/src.tar.gz" | cut -d' ' -f1)
        tar -C "$tmp" -xzf "$tmp/src.tar.gz"
        # GitHub drops the v of a tag like v0.16.0 from the folder's name.
        top=$(tar -tzf "$tmp/src.tar.gz" | head -n 1)
        top=${top%%/*}
    else
        git archive --prefix="$top/" HEAD | tar -C "$tmp" -x
        sum=
    fi
    src=$tmp/$top
    # The package as it was named at that tag (Rivet Files' was rivet before 0.13.0).
    was=$(sed -n 's/^name = "\(.*\)"/\1/p' "$src/$APP/Cargo.toml" | head -n 1)
    if [ -n "$was" ] && [ "$was" != "$PKG" ]; then PKG=$was BIN=$was; fi
    # What it builds against and runs with: its system-deps at that tag.
    deps=$(python3 -c 'import sys,tomllib; print(" ".join(tomllib.load(open(sys.argv[1],"rb")).get("package",{}).get("metadata",{}).get("rivet",{}).get("system-deps",[])))' "$src/$APP/Cargo.toml")
    for d in $deps; do
        for w in $(system_dep "$d"); do
            case "$w" in BR) kind=BR ;; R) kind=R ;; *) if [ "$kind" = BR ]; then BREQS="$BREQS $w"; else REQS="$REQS $w"; fi ;; esac
        done
    done
    INSTALL= FILES=
    also=
    put 755 "%{_target_dir}/release/$BIN" "%{_bindir}/$BIN"
    if [ -n "$LAUNCHER" ]; then
        put 644 "$APP/data/$DESKTOP" "%{_datadir}/applications/$DESKTOP"
    fi
    if [ "$APP_ID" = files ]; then
        INSTALL="$INSTALL
mkdir -p %{buildroot}%{_datadir}/icons
cp -a $APP/data/icons/hicolor %{buildroot}%{_datadir}/icons/"
        for f in $(cd "$src/$APP/data/icons" && find hicolor -type f | sort); do FILES="$FILES
%{_datadir}/icons/$f"; done
    else
        icon=$APP/data/$DIST_NAME-modern.svg
        [ -f "$src/$icon" ] || icon=$APP/data/$DIST_NAME.svg
        put 644 "$icon" "%{_datadir}/icons/hicolor/scalable/apps/$DIST_NAME.svg"
    fi
    # Rivet Shell's plugins, where the shell looks. Rivet Files' are built into it.
    if [ "$APP_ID" = shell ] && [ -d "$src/$APP/data/plugins" ]; then
        INSTALL="$INSTALL
mkdir -p %{buildroot}%{_datadir}/rivet-shell/plugins
cp -a $APP/data/plugins/. %{buildroot}%{_datadir}/rivet-shell/plugins/"
        FILES="$FILES
%{_datadir}/rivet-shell"
    fi
    # The command under the name it had before (rivetctl, rivet), for a transition: a link to
    # the program, which says its new name when it's run that way.
    if [ -n "$OLD_BIN" ] && [ "$BIN" != "$OLD_BIN" ]; then
        INSTALL="$INSTALL
ln -s $BIN %{buildroot}%{_bindir}/$OLD_BIN"
        FILES="$FILES
%{_bindir}/$OLD_BIN"
    fi
    sub= pre= DOCS=
    case "$APP_ID" in
        softcore)
            put 644 "$APP/data/softcore-session.target" "%{_userunitdir}/softcore-session.target"
            put 644 "$APP/data/softcore.portal" "%{_datadir}/xdg-desktop-portal/portals/softcore.portal"
            put 644 "$APP/data/softcore-portals.conf" "%{_datadir}/xdg-desktop-portal/softcore-portals.conf"
            DOCS="$DOCS $APP/docs/manual.md" ;;
        files)
            if [ -f "$src/$APP/data/rivet.portal" ]; then
                put 644 "$APP/data/rivet.portal" "%{_datadir}/xdg-desktop-portal/portals/rivet.portal"
                put 644 "$APP/data/org.freedesktop.impl.portal.desktop.rivet.service" "%{_datadir}/dbus-1/services/org.freedesktop.impl.portal.desktop.rivet.service"
            fi ;;
        shell)
            if [ -f "$src/$APP/data/rivet-shell.portal" ]; then
                put 644 "$APP/data/rivet-shell.portal" "%{_datadir}/xdg-desktop-portal/portals/rivet-shell.portal"
                put 644 "$APP/data/org.freedesktop.impl.portal.desktop.rivetshell.service" "%{_datadir}/dbus-1/services/org.freedesktop.impl.portal.desktop.rivetshell.service"
            fi ;;
        greeter)
            # The folder `rivet-greeter --setup` makes, for greetd's account, which is greetd on
            # Fedora and greeter on openSUSE, as on Arch (%{greeter_user}, set in the spec).
            INSTALL="$INSTALL
install -dm755 %{buildroot}%{_tmpfilesdir}
echo 'd /var/lib/rivet-greeter 1777 root root -' > %{buildroot}%{_tmpfilesdir}/rivet-greeter.conf
echo 'd /var/lib/rivet-greeter/.chosen 0755 %{greeter_user} %{greeter_user} -' >> %{buildroot}%{_tmpfilesdir}/rivet-greeter.conf"
            FILES="$FILES
%{_tmpfilesdir}/rivet-greeter.conf"
            pre="
%post
%tmpfiles_create %{_tmpfilesdir}/rivet-greeter.conf" ;;
        lockbox)
            # The PAM module where pam_unix.so is, the user unit with Softcore's session wanting
            # it, D-Bus activation and the Secret portal's file. The PAM lines are the person's to
            # add (docs/fedora.md).
            also=" -p pam-rivet-lockbox"
            put 755 "%{_target_dir}/release/libpam_rivet_lockbox.so" "%{_libdir}/security/pam_rivet_lockbox.so"
            put 644 "$APP/data/rivet-lockbox.service" "%{_userunitdir}/rivet-lockbox.service"
            INSTALL="$INSTALL
install -dm755 %{buildroot}%{_userunitdir}/softcore-session.target.wants
ln -s ../rivet-lockbox.service %{buildroot}%{_userunitdir}/softcore-session.target.wants/rivet-lockbox.service"
            FILES="$FILES
%dir %{_userunitdir}/softcore-session.target.wants
%{_userunitdir}/softcore-session.target.wants/rivet-lockbox.service"
            put 644 "$APP/data/org.rivetsoft.Lockbox1.service" "%{_datadir}/dbus-1/services/org.rivetsoft.Lockbox1.service"
            put 644 "$APP/data/rivet-lockbox.portal" "%{_datadir}/xdg-desktop-portal/portals/rivet-lockbox.portal"
            DOCS="$DOCS docs/keyring.md" ;;
    esac
    # Rivet Reader carries the pinned PDFium build utilities/lib/pdfium.sh fetches, where it
    # looks first (/usr/lib/rivet-reader), kept out of RPM's list of libraries the system offers.
    extra_src= extra_prep=
    if [ "$BUNDLE" = pdfium ]; then
        pb=$(sed -n 's/^BUILD=//p' utilities/lib/pdfium.sh)
        px=$(sed -n 's/.*x86_64) asset=[^ ]* sum=\([0-9a-f]*\).*/\1/p' utilities/lib/pdfium.sh)
        pa=$(sed -n 's/.*aarch64 | arm64) asset=[^ ]* sum=\([0-9a-f]*\).*/\1/p' utilities/lib/pdfium.sh)
        [ -n "$pb" ] && [ -n "$px" ] && [ -n "$pa" ] || { echo "Couldn't read PDFium's build and sums from utilities/lib/pdfium.sh." >&2; return 1; }
        extra_src="
# PDFium, the pinned build utilities/lib/pdfium.sh fetches (checked against \`sources\`).
Source2:        https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/$pb/pdfium-linux-x64.tgz#/%{name}_%{version}.orig-pdfium-x64.tar.gz
Source3:        https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/$pb/pdfium-linux-arm64.tgz#/%{name}_%{version}.orig-pdfium-arm64.tar.gz"
        extra_prep="
mkdir -p pdfium
%ifarch x86_64
tar -C pdfium -xzf %{SOURCE2}
%else
tar -C pdfium -xzf %{SOURCE3}
%endif"
        INSTALL="$INSTALL
install -Dpm755 pdfium/lib/libpdfium.so %{buildroot}/usr/lib/$BIN/libpdfium.so
mkdir -p %{buildroot}%{_licensedir}/%{name}/pdfium
install -pm644 pdfium/LICENSE %{buildroot}%{_licensedir}/%{name}/pdfium/pdfium-binaries.txt
install -pm644 pdfium/licenses/* %{buildroot}%{_licensedir}/%{name}/pdfium/"
        FILES="$FILES
/usr/lib/$BIN
%{_licensedir}/%{name}/pdfium"
        pdfium_sums="SHA256 (${DIST_NAME}_$ver.orig-pdfium-x64.tar.gz) = $px
SHA256 (${DIST_NAME}_$ver.orig-pdfium-arm64.tar.gz) = $pa"
    fi
    # The second packages a tag makes: Softcore's login screen entry and Rivet's cursors, Rivet
    # Shell's dynamic icons, as on Arch (utilities/lib/arch.sh).
    if [ "$APP_ID" = softcore ]; then
        sub="
%package session
Summary:        Softcore on the login screen, for Softcore on its own (rivetsoft-desktop lists Rivetsoft)
BuildArch:      noarch
Requires:       %{name} = %{version}-%{release}

%description session
Softcore's entry on the login screen, for Softcore on its own. The Rivetsoft desktop
(rivetsoft-desktop) lists Rivetsoft there instead.

%files session
%license LICENSE-MIT LICENSE-APACHE
%{_bindir}/softcore-session
%dir %{_datadir}/wayland-sessions
%{_datadir}/wayland-sessions/softcore.desktop"
        INSTALL="$INSTALL
sed '/^# Written by /d' $APP/data/softcore-session > softcore-session.sh
install -Dpm755 softcore-session.sh %{buildroot}%{_bindir}/softcore-session
sed -e 's#/usr/local/bin/softcore-session#%{_bindir}/softcore-session#' -e '/^X-Rivet-Welcome=/d' $APP/data/softcore-session.desktop > softcore.desktop
install -Dpm644 softcore.desktop %{buildroot}%{_datadir}/wayland-sessions/softcore.desktop"
        if [ -f "$src/crates/rivet-cursor/src/main.rs" ]; then
            also=" -p rivet-cursor"
            SUGS="$SUGS rivet-cursors"
            sub="$sub

%package -n rivet-cursors
Summary:        Rivetsoft's Modern, Retro, Glass and Aged Beige cursor themes for any desktop (Xcursor and hyprcursor)
Version:        $(sed -n 's/^version = "\(.*\)"/\1/p' "$src/crates/rivet-cursor/Cargo.toml" | head -n 1)

%description -n rivet-cursors
Rivetsoft's Modern, Retro, Glass and Aged Beige cursor themes for any desktop (Xcursor and
hyprcursor), and the rivet-cursors program that draws them.

%files -n rivet-cursors
%license LICENSE-MIT LICENSE-APACHE
%doc docs/cursors.md
%{_bindir}/rivet-cursors
%{_datadir}/icons/Rivet-*"
            INSTALL="$INSTALL
install -Dpm755 %{_target_dir}/release/rivet-cursors %{buildroot}%{_bindir}/rivet-cursors
%{_target_dir}/release/rivet-cursors install --to %{buildroot}%{_datadir}/icons"
        fi
    fi
    if [ "$APP_ID" = shell ] && [ -f "$src/crates/rivet-icons/src/main.rs" ]; then
        also=" -p rivet-icons"
        sub="
%package -n rivet-icons
Summary:        Rivetsoft's dynamic icons: your apps on matching tiles, in your desktop's colors, for any desktop
Version:        $(sed -n 's/^version = "\(.*\)"/\1/p' "$src/crates/rivet-icons/Cargo.toml" | head -n 1)

%description -n rivet-icons
Rivetsoft's dynamic icons: your apps on matching tiles, in your desktop's colors, for any
desktop. The theme is drawn on each computer from its apps and colors, so this package is
the program alone.

%files -n rivet-icons
%license LICENSE-MIT LICENSE-APACHE
%doc docs/dynamic-icons.md
%{_bindir}/rivet-icons"
        INSTALL="$INSTALL
install -Dpm755 %{_target_dir}/release/rivet-icons %{buildroot}%{_bindir}/rivet-icons"
    fi
}

write_spec() {
    plan_app "$1"
    [ -z "$PLAN_SKIP" ] || return 0
    dir=$OUT/$DIST_NAME
    mkdir -p "$dir"
    desc=$(printf '%s\n' "$LINE" | fold -s -w 92 | sed 's/ *$//')
    {
        echo "# Written by utilities/rivet-dev fedora-spec $APP_ID from utilities/lib/fedora.sh: change it there."
        [ -z "$pending" ] || echo "# $tag isn't out yet: fedora-srpm needs it published, or FEDORA_FROM=REF."
        echo "%global tag $tag"
        echo "%global top $top"
        echo "# Built with the workspace's release profile, which has no debug info to split out."
        echo "%global debug_package %{nil}"
        echo "# C code in crates is linked by rustc, which can't read GCC's LTO objects."
        echo "%global _lto_cflags %{nil}"
        echo "%global _target_dir target"
        if [ "$APP_ID" = greeter ]; then
            echo "# greetd's account: greetd on Fedora, greeter on openSUSE (and Arch)."
            echo "%if 0%{?suse_version}"
            echo "%global greeter_user greeter"
            echo "%else"
            echo "%global greeter_user greetd"
            echo "%endif"
        fi
        [ "$BUNDLE" != pdfium ] || echo "%global __provides_exclude_from ^/usr/lib/$BIN/.*\$"
        echo
        printf '%-16s%s\n' Name: "$DIST_NAME" Version: "$ver" Release: '1%{?dist}' Summary: "$DESC"
        printf '%-16s%s\n' License: "MIT OR Apache-2.0" URL: "https://github.com/rivetsoft/apps"
        printf '%-16s%s\n' Source0: 'https://github.com/rivetsoft/apps/archive/refs/tags/%{tag}.tar.gz#/%{name}_%{version}.orig.tar.gz'
        echo "# Every crate it builds with, from cargo vendor: fedora-srpm makes it (docs/fedora.md)."
        printf '%-16s%s\n' Source1: '%{name}_%{version}.orig-vendor.tar.xz'
        [ -z "$extra_src" ] || printf '%s\n' "${extra_src#?}"
        printf '%-16s%s\n' ExclusiveArch: "x86_64 aarch64"
        echo
        lines BuildRequires "cargo >= $RUST_MIN" "rust >= $RUST_MIN" gcc pkgconfig $BREQS
        [ "$APP_ID" != greeter ] || lines BuildRequires systemd-rpm-macros
        [ "$APP_ID" != lockbox ] || lines BuildRequires systemd-rpm-macros
        [ "$APP_ID" != softcore ] || lines BuildRequires systemd-rpm-macros
        lines_suse Requires $(printf '%s\n' $REQS | awk '!seen[$0]++')
        [ -z "$RECS" ] || lines_suse Recommends $RECS
        [ -z "$SUGS" ] || lines_suse Suggests $SUGS
        # openSUSE's build checks that every folder a package installs into is owned by a
        # package in the build root: the hicolor and D-Bus ones are, by these.
        own=
        case "$FILES" in *"/icons/hicolor/"*) own="$own hicolor-icon-theme" ;; esac
        case "$FILES" in *"/dbus-1/services/"*) own="$own dbus-1-common" ;; esac
        if [ -n "$own" ]; then
            echo "%if 0%{?suse_version}"
            lines BuildRequires $own
            lines Requires $own
            echo "%endif"
        fi
        [ -z "$CONFLICTS" ] || lines Conflicts $CONFLICTS
        [ -z "$PROVIDES" ] || lines Provides $PROVIDES
        # A package under the name it had before a rename: this one takes its place on an upgrade.
        for o in $OBSOLETES; do
            echo "Obsoletes:      $o < %{version}-%{release}"
            echo "Provides:       $o = %{version}-%{release}"
        done
        echo
        echo "%description"
        printf '%s\n' "$desc"
        echo
        echo "%prep"
        echo "%autosetup -n %{top} -a 1"
        echo "mkdir -p .cargo"
        echo "cat vendor/.vendor-config.toml >> .cargo/config.toml$extra_prep"
        echo
        echo "%build"
        echo "export CARGO_HOME=\$PWD/.cargo-home"
        echo "cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p $PKG$also"
        echo
        echo "%install$INSTALL"
        echo "$pre" | sed '/^$/d'
        [ -z "$pre" ] || echo
        echo "%files"
        echo "%license LICENSE-MIT LICENSE-APACHE"
        echo "%doc $APP/README.md $APP/CHANGELOG.md$DOCS"
        printf '%s\n' "$FILES" | sed '/^$/d'
        # The portal folders, which no package in openSUSE's build root owns.
        case "$FILES" in *"/xdg-desktop-portal/"*)
            echo "%if 0%{?suse_version}"
            echo "%dir %{_datadir}/xdg-desktop-portal"
            case "$FILES" in *"/xdg-desktop-portal/portals/"*) echo "%dir %{_datadir}/xdg-desktop-portal/portals" ;; esac
            echo "%endif" ;;
        esac
        printf '%s\n' "$sub"
        echo
        echo "%changelog"
        if [ -z "$pending" ]; then
            when=$(git log -1 --format=%cd --date=format:'%a %b %d %Y' "$tag")
        else
            when=$(date -u +'%a %b %d %Y')
        fi
        echo "* $when ulinaaron <2819298+ulinaaron@users.noreply.github.com> - $ver-1"
        echo "- $tag ($APP/CHANGELOG.md)"
    } > "$dir/$DIST_NAME.spec"
    {
        [ -z "$sum" ] || echo "SHA256 (${DIST_NAME}_$ver.orig.tar.gz) = $sum"
        [ -z "${pdfium_sums:-}" ] || echo "$pdfium_sums"
    } > "$dir/sources"
    [ -s "$dir/sources" ] || rm -f "$dir/sources"
    rm -rf "$tmp"
    echo "$dir/$DIST_NAME.spec: $DIST_NAME $ver${pending:+ (not released yet)}"
}

# rivetsoft-desktop must bring every released app that isn't held, and nothing that isn't one.
check_desktop() {
    . utilities/lib/apps.sh
    spec=$OUT/rivetsoft-desktop/rivetsoft-desktop.spec
    have=$(sed -n 's/^Requires: *\([a-z0-9-]*\).*/\1/p' "$spec")
    bad=
    for a in $ALL_APPS; do
        (app_select "$a" && [ -z "$HOLD" ]) || continue
        app_select "$a"
        case "$APP_ID" in icons | cursors) continue ;; esac
        name=$(package_name "$OUT")
        brings_package "$have" "$name" || { echo "$spec doesn't require $name, a released app." >&2; bad=1; }
    done
    for pk in $have; do
        is_app "$pk" || continue
        (app_select "$pk" && [ -z "$HOLD" ]) || { echo "$spec requires $pk, which is held." >&2; bad=1; }
    done
    for a in $ALL_APPS; do
        (app_select "$a" && [ -z "$HOLD" ] && case "$APP_ID" in icons | cursors) false ;; esac) || continue
        app_select "$a"
        name=$(package_name "$OUT")
        [ -f "$OUT/$name/$name.spec" ] || { echo "No $OUT/$name/$name.spec: run utilities/rivet-dev fedora-spec $APP_ID." >&2; bad=1; }
    done
    [ -z "$bad" ]
}

# vendor ARCHIVE OUT: every crate the tree in ARCHIVE builds with, from cargo vendor, as one
# tarball holding vendor/, with the lines .cargo/config.toml needs to use it in
# vendor/.vendor-config.toml (cargo passes over dot files there). Packed the same way each time.
vendor() {
    command -v cargo >/dev/null || { echo "Vendoring the crates needs cargo." >&2; exit 1; }
    echo "Vendoring the crates…"
    vw=$(mktemp -d)
    tar -C "$vw" -xzf "$1"
    vtop=$(ls "$vw")
    (cd "$vw/$vtop" && cargo vendor --locked --versioned-dirs vendor > vendor-config.toml)
    sed -n '/^\[source/,$p' "$vw/$vtop/vendor-config.toml" > "$vw/$vtop/vendor/.vendor-config.toml"
    tar -C "$vw/$vtop" --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -cf - vendor | xz -T0 --block-size=32MiB -6 > "$2"
    rm -rf "$vw"
}

# The source RPM for one spec: its sources fetched and checked, the crates vendored, the files
# beside it (and any folder a "# rivet-files:" line names) copied, then rpmbuild -bs.
srpm() {
    spec=$1
    outdir=${2:-dist/fedora}
    [ -f "$spec" ] || { echo "No spec at $spec." >&2; exit 1; }
    command -v rpmbuild >/dev/null && command -v rpmspec >/dev/null || { echo "fedora-srpm needs rpmbuild (rpm-build)." >&2; exit 1; }
    mkdir -p "$outdir"
    outdir=$(cd "$outdir" && pwd)
    here=$(cd "$(dirname "$spec")" && pwd)
    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    mkdir -p "$work/SOURCES"
    # COPR's builds (.copr/Makefile) add when they were made to the release, 1.202701311200, so
    # each build, a rebuild of the same version included, is newer to dnf than the last.
    if [ -n "${FEDORA_STAMP:-}" ]; then
        sed "s/^\(Release: *[0-9][0-9]*\)%{?dist}/\1.$FEDORA_STAMP%{?dist}/" "$spec" > "$work/$(basename "$spec")"
        spec=$work/$(basename "$spec")
    fi
    for f in "$here"/*; do [ "$(basename "$f")" = sources ] || cp -p "$f" "$work/SOURCES/"; done
    for d in $(sed -n 's/^# rivet-files: //p' "$spec"); do cp -p "$ROOT/$d"/* "$work/SOURCES/"; done
    name=$(rpmspec -q --srpm --qf '%{name}' "$spec")
    ver=$(rpmspec -q --srpm --qf '%{version}' "$spec")
    # Sources with a URL are fetched; a #/NAME after it is the file's name.
    rpmspec -P "$spec" | sed -n 's/^Source[0-9]*: *\(https:[^ ]*\)$/\1/p' | while read -r url; do
        file=${url##*/}
        case "$url" in *'#/'*) file=${url##*#/} url=${url%%#/*} ;; esac
        if [ "$file" = "${name}_$ver.orig.tar.gz" ] && [ -n "${FEDORA_FROM:-}" ]; then
            top=$(sed -n 's/^%global top //p' "$spec")
            if [ -f "$FEDORA_FROM" ]; then
                cp "$FEDORA_FROM" "$work/SOURCES/$file"
            else
                echo "Packing $FEDORA_FROM as $top (FEDORA_FROM)…"
                git -C "$ROOT" archive --format=tar.gz --prefix="$top/" "$FEDORA_FROM" > "$work/SOURCES/$file"
            fi
            continue
        fi
        echo "Fetching $url…"
        curl -fsSL --proto '=https' --retry 3 -o "$work/SOURCES/$file" "$url"
        want=$(sed -n "s/^SHA256 ($file) = //p" "$here/sources" 2>/dev/null)
        [ -n "$want" ] || { echo "$here/sources has no sha256 for $file." >&2; exit 1; }
        echo "$want  $work/SOURCES/$file" | sha256sum -c --quiet - || { echo "$file isn't what $here/sources says." >&2; exit 1; }
    done
    # The crates, when the spec builds with cargo.
    if grep -q '^Source1: *%{name}_%{version}.orig-vendor.tar.xz' "$spec"; then
        vendor "$work/SOURCES/${name}_$ver.orig.tar.gz" "$work/SOURCES/${name}_$ver.orig-vendor.tar.xz"
    fi
    rpmbuild -bs --define "_sourcedir $work/SOURCES" --define "_srcrpmdir $outdir" --define "_topdir $work" "$spec"
}

# Sourced by utilities/lib/debian.sh and obs.sh for the functions above.
[ -z "${RIVET_PACKAGING_LIB:-}" ] || return 0
cmd=${1:-}
[ $# -gt 0 ] && shift
case "$cmd" in
    spec)
        . utilities/lib/apps.sh
        git fetch -q --force --tags origin 2>/dev/null || echo "Couldn't fetch tags from GitHub; using the ones here." >&2
        if [ $# -eq 0 ] || [ "$1" = all ]; then
            set --
            for a in $ALL_APPS; do
                (app_select "$a" && [ -z "$HOLD" ] && case "$APP_ID" in icons | cursors) false ;; esac) && set -- "$@" "$a"
            done
        fi
        for a in "$@"; do
            case " $EXTRAS " in *" $a "*) echo "$OUT/$a/$a.spec is written by hand: raise its Version to publish a change."; continue ;; esac
            (write_spec "$a")
        done ;;
    srpm) srpm "$@" ;;
    check)
        check_desktop
        echo "$OUT/rivetsoft-desktop matches the released apps." ;;
    *) echo "usage: utilities/lib/fedora.sh spec [APP… | all] | srpm SPEC [OUTDIR] | check" >&2; exit 2 ;;
esac
