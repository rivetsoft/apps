#!/bin/sh
# Debian and Ubuntu packages for the released apps, built on the openSUSE Build Service (OBS) for
# Debian 13, Ubuntu 24.04 and Ubuntu 26.04 (docs/obs.md).
#
#   utilities/rivet-dev deb-source [APP… | all]   packaging/debian/<dist>/ at the app's last release
#   utilities/rivet-dev deb-check                 rivetsoft-desktop depends on every released app, and nothing else
#
# Each folder in packaging/debian is a debian/ folder. It builds the same source as the app's
# Fedora spec (the release tag's archive, checked against packaging/fedora/<dist>/sources, with
# its crates vendored beside it as the orig-vendor component), so utilities/rivet-dev obs-source
# puts one copy of each tarball in the OBS package, for the spec and the .dsc to share.
#
# The folders are written from the plan fedora.sh makes for the spec (plan_app: the tag, what to
# build, what to install where) and the Debian names in the tables below, so change them here or
# in fedora.sh and run deb-source again rather than editing one by hand. rivetsoft-desktop and
# rivet-wallpapers are written by hand, like their Fedora specs.
#
# Rust: the apps need RUST_MIN (fedora.sh). Debian 13 has it in main as rustc-web and cargo-web
# (1.96, which provide rustc and cargo), Ubuntu as the versioned rustc-1.97 and cargo-1.97 in
# -updates. Build-Depends names those first, and debian/rules puts the newest versioned one
# (/usr/lib/rust-1.NN/bin) in front of PATH.
set -eu
RIVET_PACKAGING_LIB=1
. "$(CDPATH= cd -- "$(dirname "$0")" && pwd)/fedora.sh"
DOUT=packaging/debian
DEB_EXTRAS="rivet-wallpapers rivetsoft-desktop"
# The Rust Ubuntu has as rustc-1.NN, the first choice in Build-Depends.
UBUNTU_RUST=1.97
MAINTAINER="ulinaaron <2819298+ulinaaron@users.noreply.github.com>"

# The libraries every app with a window loads at run time (winit, glutin), which dpkg-shlibdeps
# can't see.
DEB_WINDOW="hicolor-icon-theme fontconfig libwayland-client0 libwayland-cursor0 libwayland-egl1 libxkbcommon0 libxkbcommon-x11-0 libxcb1 libx11-6 libxcursor1 libxi6 libxrandr2 libegl1 libglx0 libegl-mesa0"

# What a key in an app's system-deps needs on Debian and Ubuntu: to build (BD) or to run (D).
# Linked libraries are found by dpkg-shlibdeps.
deb_system_dep() {
    case "$1" in
        xkbcommon) echo "D libxkbcommon0 libxkbcommon-x11-0" ;;
        xkbcommon-dev) echo "BD libxkbcommon-dev" ;;
        pam-dev) echo "BD libpam0g-dev" ;;
        mpv) echo "D libmpv2" ;;
        pipewire) echo "D pipewire-bin" ;;
        pipewire-dev) echo "BD libpipewire-0.3-dev" ;;
        libseat) echo "BD libseat-dev" ;;
        libinput) echo "BD libinput-dev" ;;
        libudev) echo "BD libudev-dev" ;;
        gbm) echo "BD libgbm-dev" ;;
        libdrm) echo "BD libdrm-dev" ;;
        egl) echo "BD libegl-dev" ;;
        wayland) echo "BD libwayland-dev" ;;
        libdisplay-info) echo "BD libdisplay-info-dev" ;;
        libclang) echo "BD libclang-dev clang" ;;
        pdfium) ;;
        *) echo "No Debian package for system-deps key $1 in utilities/lib/debian.sh." >&2; return 1 ;;
    esac
}

# What each package needs beyond its system-deps, the Debian way: Depends, Recommends, Suggests.
# xwayland-satellite isn't in Debian or Ubuntu, so nothing names it.
deb_app_meta() {
    DDEPS=$DEB_WINDOW DRECS= DSUGS= SECTION=x11
    case "$APP_ID" in
        files) DSUGS="ffmpeg udisks2" ;;
        notes) DSUGS="hunspell-en-us" ;;
        edit | terminal | reader | longshot | calendar | color | snip | cinema | vice | ftp | manager) ;;
        shell) DSUGS="wl-clipboard playerctl wireplumber pulseaudio-utils upower network-manager bluez power-profiles-daemon polkitd" ;;
        greeter)
            DDEPS="$DDEPS greetd"
            DSUGS="cage softcore sway" SECTION=admin ;;
        lockbox)
            # pam-auth-update (libpam-runtime) adds its PAM lines (debian/rivet-lockbox.postinst).
            DDEPS="dbus libpam-runtime"
            DSUGS="xdg-desktop-portal" SECTION=utils ;;
        softcore)
            DDEPS="hicolor-icon-theme fontconfig libegl1 libegl-mesa0 libgl1-mesa-dri"
            DSUGS="rivet-shell pipewire xdg-desktop-portal rivet-files" ;;
        fetch) DDEPS="hicolor-icon-theme" SECTION=utils ;;
        tui)
            DDEPS="hicolor-icon-theme curl tar coreutils"
            DSUGS="git rustc cargo" SECTION=admin ;;
        build)
            DDEPS="hicolor-icon-theme git"
            DSUGS="rustc cargo curl squashfs-tools gh" SECTION=devel ;;
        *) echo "No Debian package details for $TITLE in utilities/lib/debian.sh." >&2; return 1 ;;
    esac
    case "$APP_ID" in
        ftp) DDEPS="$DDEPS openssh-client" ;;
        vice) DDEPS="$DDEPS libarchive-tools tar unzip zip" ;;
        calendar) DDEPS="$DDEPS curl" ;;
        manager) DDEPS="$DDEPS curl tar coreutils" SECTION=admin ;;
        snip) DSUGS="grim wl-clipboard" ;;
        color) DSUGS="grim slurp wl-clipboard" ;;
        longshot) DSUGS="libheif1 imagemagick ffmpeg" ;;
    esac
}

# Words as a control field's value: "a, b, c", in order, each once.
commas() {
    printf '%s\n' "$@" | awk 'NF && !seen[$0]++' | paste -sd, - | sed 's/,/, /g'
}

# A spec's paths in Debian's: RPM's macros as the folders they stand for. $MA is the multiarch
# triplet install.sh is given (PAM modules live in /usr/lib/<triplet>/security).
deb_paths() {
    sed -e 's#%{buildroot}#$D#g' \
        -e 's#%{_libdir}/security#/usr/lib/$MA/security#g' \
        -e 's#%{_bindir}#/usr/bin#g' \
        -e 's#%{_datadir}#/usr/share#g' \
        -e 's#%{_userunitdir}#/usr/lib/systemd/user#g' \
        -e 's#%{_tmpfilesdir}#/usr/lib/tmpfiles.d#g' \
        -e 's#%{_target_dir}#target#g' \
        -e "s#%{_licensedir}/%{name}#/usr/share/doc/$DIST_NAME#g" \
        -e 's#%{_sysconfdir}#/etc#g' \
        -e 's#%{greeter_user}#_greetd#g' \
        -e "s#%{name}#$DIST_NAME#g"
}

# A %files list as a debian/PKG.install list: the paths alone, relative, from debian/tmp.
install_list() {
    grep -v -e '^%license' -e '^%doc' -e '^%dir ' -e '^$' | sed -e 's#^%config(noreplace) ##' | deb_paths | sed -e 's#^/##' -e 's#\$MA#*#g'
}

# The line each written file starts with, after its #! line.
note() {
    echo "# Written by utilities/rivet-dev deb-source $APP_ID from utilities/lib/debian.sh: change it there."
}

write_debian() {
    plan_app "$1"
    [ -z "$PLAN_SKIP" ] || return 0
    deb_app_meta
    dir=$DOUT/$DIST_NAME
    rm -rf "$dir"
    mkdir -p "$dir/source"
    # Build and run dependencies from system-deps at the tag.
    DBDEPS=
    for d in $deps; do
        for w in $(deb_system_dep "$d"); do
            case "$w" in BD) kind=BD ;; D) kind=D ;; *) if [ "$kind" = BD ]; then DBDEPS="$DBDEPS $w"; else DDEPS="$DDEPS $w"; fi ;; esac
        done
    done
    arch="amd64 arm64"
    desc=$(printf '%s\n' "$LINE" | fold -s -w 78 | sed -e 's/ *$//' -e 's/^/ /')
    if [ -z "$pending" ]; then
        when=$(git log -1 --format=%cD "$tag")
    else
        when=$(date -u -R)
    fi
    # The second packages a tag makes (softcore-session, rivet-cursors, rivet-icons), from the spec's.
    subs=$(printf '%s\n' "$sub" | sed -n -e 's/^%package -n \(.*\)/\1/p' -e "s/^%package \(.*\)/$DIST_NAME-\1/p")
    {
        echo "Source: $DIST_NAME"
        echo "Section: $SECTION"
        echo "Priority: optional"
        echo "Maintainer: $MAINTAINER"
        echo "Rules-Requires-Root: no"
        echo "Build-Depends: $(commas "debhelper-compat (= 13)" "cargo-$UBUNTU_RUST | cargo-web (>= $RUST_MIN) | cargo (>= $RUST_MIN)" "rustc-$UBUNTU_RUST | rustc-web (>= $RUST_MIN) | rustc (>= $RUST_MIN)" "pkgconf | pkg-config" $DBDEPS)"
        echo "Standards-Version: 4.7.0"
        echo "Homepage: https://github.com/rivetsoft/apps"
        echo
        echo "Package: $DIST_NAME"
        echo "Architecture: $arch"
        echo "Depends: $(commas '${shlibs:Depends}' '${misc:Depends}' $DDEPS)"
        [ -z "$DRECS" ] || echo "Recommends: $(commas $DRECS)"
        [ -z "$DSUGS" ] || echo "Suggests: $(commas $DSUGS)"
        # A package under the name it had before a rename (fedora.sh's OBSOLETES): its files are
        # this one's now. apt never swaps a package for one of another name, so an empty package
        # under the old name, below, brings this one in on an upgrade.
        if [ -n "$OBSOLETES" ]; then
            old=
            for p in $OBSOLETES; do old="$old${old:+, }$p (<< \${source:Version})"; done
            echo "Replaces: $old"
            echo "Breaks: $old"
        fi
        echo "Description: $DESC"
        printf '%s\n' "$desc"
        for p in $OBSOLETES; do
            echo
            echo "Package: $p"
            echo "Section: oldlibs"
            echo "Architecture: all"
            echo "Depends: $(commas '${misc:Depends}' "$DIST_NAME (>= \${source:Version})")"
            echo "Description: Renamed to $DIST_NAME (empty package)"
            echo " $p is $DIST_NAME now. This empty package brings $DIST_NAME in on an"
            echo " upgrade, and can be removed afterwards."
        done
        for p in $subs; do
            # Its summary and description, from the spec's %package and %description.
            case "$p" in
                "$DIST_NAME"-*) hdr="%package ${p#"$DIST_NAME"-}" dhdr="%description ${p#"$DIST_NAME"-}" ;;
                *) hdr="%package -n $p" dhdr="%description -n $p" ;;
            esac
            summary=$(printf '%s\n' "$sub" | awk -v h="$hdr" '$0==h{f=1;next} f&&/^Summary:/{sub(/^Summary: */,"");print;exit}')
            long=$(printf '%s\n' "$sub" | awk -v h="$dhdr" '$0==h{f=1;next} f&&/^$/{exit} f' | tr '\n' ' ' | fold -s -w 78 | sed -e 's/ *$//' -e 's/^/ /')
            echo
            echo "Package: $p"
            if [ "$p" = "$DIST_NAME-session" ]; then
                echo "Architecture: all"
                echo "Depends: $(commas '${misc:Depends}' "$DIST_NAME (>= \${source:Version})")"
            else
                echo "Architecture: $arch"
                echo "Depends: $(commas '${shlibs:Depends}' '${misc:Depends}')"
            fi
            echo "Description: $summary"
            printf '%s\n' "$long"
        done
    } > "$dir/control"
    # The app's version, Debian revision 1 (OBS adds its build count to it).
    {
        echo "$DIST_NAME ($ver-1) unstable; urgency=medium"
        echo
        echo "  * $tag ($APP/CHANGELOG.md)"
        echo
        echo " -- $MAINTAINER  $when"
    } > "$dir/changelog"
    echo "3.0 (quilt)" > "$dir/source/format"
    # What the spec's %install does, in Debian's folders.
    {
        echo "#!/bin/sh"
        note
        echo "# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does."
        echo "set -eu"
        echo 'D=$1 MA=$2'
        printf '%s\n' "$INSTALL" | sed '/^$/d' | deb_paths
        if [ "$APP_ID" = lockbox ]; then
            echo "# pam-auth-update's profile for the PAM lines (debian/rivet-lockbox.postinst)."
            echo 'install -Dpm644 debian/pam-configs/rivet-lockbox $D/usr/share/pam-configs/rivet-lockbox'
        fi
    } > "$dir/install.sh"
    # Which files go in which package.
    printf '%s\n' "$FILES" | install_list > "$dir/$DIST_NAME.install"
    [ "$APP_ID" != lockbox ] || echo "usr/share/pam-configs/rivet-lockbox" >> "$dir/$DIST_NAME.install"
    for p in $subs; do
        case "$p" in "$DIST_NAME"-*) fh="%files ${p#"$DIST_NAME"-}" ;; *) fh="%files -n $p" ;; esac
        printf '%s\n' "$sub" | awk -v h="$fh" '$0==h{f=1;next} f&&/^$/{exit} f' | install_list > "$dir/$p.install"
    done
    printf '%s\n' $APP/README.md $APP/CHANGELOG.md $DOCS > "$dir/$DIST_NAME.docs"
    # The second packages that have versions of their own (rivet-cursors, rivet-icons).
    vers=
    for p in $subs; do
        v=$(printf '%s\n' "$sub" | awk -v h="%package -n $p" '$0==h{f=1;next} f&&/^Version:/{print $2;exit} f&&/^$/{exit}')
        [ -z "$v" ] || vers="$vers
	dh_gencontrol -p$p -- -v$v-\$(DEB_REVISION)"
    done
    {
        echo "#!/usr/bin/make -f"
        note
        echo "include /usr/share/dpkg/architecture.mk"
        echo "include /usr/share/dpkg/pkg-info.mk"
        echo "DEB_REVISION := \$(lastword \$(subst -, ,\$(DEB_VERSION)))"
        echo "# GCC's LTO objects would reach the C code rustc links, which can't read them."
        echo "export DEB_BUILD_MAINT_OPTIONS = optimize=-lto"
        echo "export CARGO_HOME := \$(CURDIR)/debian/cargo-home"
        echo "# Ubuntu's versioned Rust (rustc-1.NN, in /usr/lib/rust-1.NN/bin), the newest there;"
        echo "# Debian's rustc-web is on PATH already."
        echo "RUST_BIN := \$(lastword \$(sort \$(wildcard /usr/lib/rust-1.*/bin)))"
        echo "ifneq (\$(RUST_BIN),)"
        echo "export PATH := \$(RUST_BIN):\$(PATH)"
        echo "endif"
        echo "JOBS := \$(patsubst parallel=%,%,\$(filter parallel=%,\$(DEB_BUILD_OPTIONS)))"
        echo
        echo "%:"
        echo "	dh \$@"
        echo
        echo "override_dh_auto_configure:"
        echo "	mkdir -p .cargo"
        echo "	cat vendor/.vendor-config.toml > .cargo/config.toml"
        if [ "$BUNDLE" = pdfium ]; then
            echo "	rm -rf pdfium"
            echo "	cp -a \$(if \$(filter arm64,\$(DEB_HOST_ARCH)),pdfium-arm64,pdfium-x64) pdfium"
        fi
        echo
        echo "override_dh_auto_build:"
        echo "	rustc --version"
        echo "	cargo build --frozen --offline --release \$(if \$(JOBS),-j \$(JOBS)) -p $PKG$also"
        echo
        echo "override_dh_auto_test:"
        echo
        echo "override_dh_auto_install:"
        echo "	sh debian/install.sh \$(CURDIR)/debian/tmp \$(DEB_HOST_MULTIARCH)"
        echo
        echo "# Nothing is turned on for every account: Softcore's session starts the units it wants."
        echo "override_dh_installsystemduser:"
        echo
        echo "override_dh_dwz:"
        echo
        echo "override_dh_strip:"
        echo "	dh_strip --no-automatic-dbgsym"
        if [ "$BUNDLE" = pdfium ]; then
            echo
            echo "# PDFium is Reader's own, in /usr/lib/$BIN, not a library for others."
            echo "override_dh_makeshlibs:"
            echo "	dh_makeshlibs -X/usr/lib/$BIN"
            echo
            echo "override_dh_shlibdeps:"
            echo "	dh_shlibdeps -l\$(CURDIR)/debian/$DIST_NAME/usr/lib/$BIN"
        fi
        if [ -n "$vers" ]; then
            echo
            echo "override_dh_gencontrol:"
            printf '%s\n' "$vers" | sed '/^$/d'
            echo "	dh_gencontrol --remaining-packages"
        fi
        echo
        echo "override_dh_auto_clean:"
        echo "	rm -rf target .cargo pdfium debian/cargo-home"
        echo
        echo "# The crates' files are in their checksums, *.orig ones too, which dh_clean would remove."
        echo "override_dh_clean:"
        echo "	dh_clean -X./vendor/"
    } > "$dir/rules"
    chmod 755 "$dir/rules" "$dir/install.sh"
    # Licenses: the apps', the crates' and, for Reader, PDFium's.
    {
        echo "Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/"
        echo "Upstream-Name: $DIST_NAME"
        echo "Source: https://github.com/rivetsoft/apps"
        echo
        echo "Files: *"
        echo "Copyright: $(sed -n '1s/^Copyright (c) //p' LICENSE-MIT)"
        echo "License: MIT or Apache-2.0"
        echo
        echo "Files: vendor/*"
        echo "Copyright: The authors of each crate, named in its Cargo.toml"
        echo "License: Each crate's own, named in its Cargo.toml"
        if [ "$BUNDLE" = pdfium ]; then
            echo
            echo "Files: pdfium-x64/* pdfium-arm64/*"
            echo "Copyright: The PDFium authors, and the pdfium-binaries authors"
            echo "License: BSD-3-Clause and others, listed in /usr/share/doc/$DIST_NAME/pdfium"
        fi
        echo
        echo "License: MIT or Apache-2.0"
        echo " Licensed under the MIT license or the Apache License, Version 2.0, at your"
        echo " option. The Apache License 2.0 is in /usr/share/common-licenses/Apache-2.0;"
        echo " the MIT license follows."
        echo " ."
        sed -e 's/^$/./' -e 's/^/ /' LICENSE-MIT
    } > "$dir/copyright"
    case "$APP_ID" in
        greeter)
            {
                echo "#!/bin/sh"
                note
                echo "# The folder rivet-greeter --setup makes, for greetd's account (_greetd)."
                echo "set -e"
                echo 'if [ "$1" = configure ] && command -v systemd-tmpfiles >/dev/null; then'
                echo "    systemd-tmpfiles --create rivet-greeter.conf || true"
                echo "fi"
                echo "#DEBHELPER#"
            } > "$dir/$DIST_NAME.postinst" ;;
        lockbox)
            # Unlocks the login keyring with the login password for every login through
            # common-auth and common-session (greetd's included), as libpam-gnome-keyring's
            # profile does, and follows password changes through common-password. The lines are
            # optional and the module always returns PAM_IGNORE, so no login fails on it.
            mkdir -p "$dir/pam-configs"
            {
                echo "Name: Rivet Lockbox: unlock the login keyring with the login password"
                echo "Default: yes"
                echo "Priority: 0"
                echo "Auth-Type: Additional"
                echo "Auth:"
                echo "	optional	pam_rivet_lockbox.so"
                echo "Session-Type: Additional"
                echo "Session:"
                echo "	optional	pam_rivet_lockbox.so"
                echo "Password-Type: Additional"
                echo "Password:"
                echo "	optional	pam_rivet_lockbox.so"
            } > "$dir/pam-configs/rivet-lockbox"
            {
                echo "#!/bin/sh"
                note
                echo "set -e"
                echo 'if [ "$1" = configure ]; then'
                echo "    pam-auth-update --package"
                echo "fi"
                echo "#DEBHELPER#"
            } > "$dir/$DIST_NAME.postinst"
            {
                echo "#!/bin/sh"
                note
                echo "set -e"
                echo 'if [ "$1" = remove ]; then'
                echo "    pam-auth-update --package --remove rivet-lockbox"
                echo "fi"
                echo "#DEBHELPER#"
            } > "$dir/$DIST_NAME.prerm" ;;
    esac
    rm -rf "$tmp"
    echo "$dir: $DIST_NAME $ver${pending:+ (not released yet)}"
}

# rivetsoft-desktop must depend on every released app that isn't held, and nothing that isn't
# one, and each app's folder must build the release its Fedora spec does.
check_deb_desktop() {
    . utilities/lib/apps.sh
    ctl=$DOUT/rivetsoft-desktop/control
    have=$(awk '/^#/{next} /^Depends:/{f=1} f&&/^[A-Z]/&&!/^Depends:/{f=0} f' "$ctl" | sed 's/^Depends://' | tr ',' '\n' | sed -e 's/([^)]*)//' -e 's/|.*//' -e 's/^ *//' -e 's/ *$//' | sed '/^$/d')
    bad=
    for a in $ALL_APPS; do
        (app_select "$a" && [ -z "$HOLD" ] && case "$APP_ID" in icons | cursors) false ;; esac) || continue
        app_select "$a"
        name=$(package_name "$DOUT")
        brings_package "$have" "$name" || { echo "$ctl doesn't depend on $name, a released app." >&2; bad=1; }
        [ -f "$DOUT/$name/control" ] || { echo "No $DOUT/$name: run utilities/rivet-dev deb-source $APP_ID." >&2; bad=1; continue; }
        st=$(sed -n 's/^%global tag //p' "packaging/fedora/$name/$name.spec" 2>/dev/null)
        dt=$(sed -n '3s/^  \* \([^ ]*\) .*/\1/p' "$DOUT/$name/changelog")
        [ "$st" = "$dt" ] || { echo "$DOUT/$name builds $dt and its Fedora spec $st: run utilities/rivet-dev deb-source $APP_ID." >&2; bad=1; }
    done
    for pk in $have; do
        is_app "$pk" || continue
        (app_select "$pk" && [ -z "$HOLD" ]) || { echo "$ctl depends on $pk, which is held." >&2; bad=1; }
    done
    [ -z "$bad" ]
}

cmd=${1:-}
[ $# -gt 0 ] && shift
case "$cmd" in
    source)
        . utilities/lib/apps.sh
        git fetch -q --tags origin 2>/dev/null || echo "Couldn't fetch tags from GitHub; using the ones here." >&2
        if [ $# -eq 0 ] || [ "$1" = all ]; then
            set --
            for a in $ALL_APPS; do
                (app_select "$a" && [ -z "$HOLD" ] && case "$APP_ID" in icons | cursors) false ;; esac) && set -- "$@" "$a"
            done
        fi
        for a in "$@"; do
            case " $DEB_EXTRAS " in *" $a "*) echo "$DOUT/$a is written by hand: raise its changelog's version to publish a change."; continue ;; esac
            (write_debian "$a")
        done ;;
    check)
        check_deb_desktop
        echo "$DOUT/rivetsoft-desktop matches the released apps." ;;
    *) echo "usage: utilities/lib/debian.sh source [APP… | all] | check" >&2; exit 2 ;;
esac
