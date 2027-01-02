#!/bin/sh
# Which app a command works on. Sourced by the other scripts:
#
#   . utilities/lib/apps.sh
#   app_select "$RIVET_APP"     # files (the default), or any name in ALL_APPS
#
# sets APP_ID, APP (its folder), PKG (the cargo package), BIN (the program), TITLE,
# TAG_PREFIX (release tags are "$TAG_PREFIX$VERSION"), DIST_NAME (archive names, and the name of
# its desktop file and icon in data/) and DESKTOP (the desktop file the archive and AppImage carry).
# Rivet Files keeps plain vX.Y.Z tags so its downloads and AUR packages carry on.
# Rivet Manager reads the same names from the catalog of apps (docs/catalog.md, made from each
# app's Cargo.toml by `rivet-build catalog`), and a test checks that it lists every app here: change
# both together.

# Every app that is released, in the order the release commands go through them. An app with
# HOLD=1 below is held back: `release-all`, `ship all` and `live all` pass over it and Rivet
# Welcome doesn't offer it, and `release` and `bump` refuse it even when it's named: releasing it
# takes removing HOLD=1 from its line. A held app also gets no nightly edge build unless it has
# EDGE_WHILE_HELD=1 too. See docs/releasing.md.
ALL_APPS="files notes edit terminal ftp snip shell softcore vice calendar color fetch icons cursors longshot reader cinema greeter mail contacts bookmarks recap tui build riveting manager calc gauge gaugectl diskjockey lockbox"

app_select() {
    # STABLE=1: published as a full release, not a pre-release (Rivet Welcome badges
    # pre-releases "Alpha"). Rivet Files is always "latest"; the others never are.
    # HOLD=1: not ready to go out; commands that go through every app pass over it.
    # EDGE_WHILE_HELD=1: held, but its nightly edge builds still go out, and Rivet Welcome offers
    # them to people on the Edge channel (the catalog's edge_while_held, which a test checks
    # against this file).
    STABLE=
    HOLD=
    EDGE_WHILE_HELD=
    # COMPOSITOR=1: Softcore. Its release is the archive alone, built on Ubuntu 24.04 by
    # release-softcore.sh (no AppImage: the login screen starts it), with no edge build. Its Arch
    # package is built from source like the others' (utilities/lib/arch.sh).
    COMPOSITOR=
    # SYSTEM=1: installed for everyone, as root, by the install.sh in its archive (Rivet Greeter:
    # greetd runs it as its own user, which can't reach anyone's ~/.local/bin). Its release is the
    # archive alone, with no AppImage and no edge build, and Rivet Manager and rivet-tui don't
    # install it.
    SYSTEM=
    # Libraries the release carries beside the program (pdfium: utilities/lib/pdfium.sh).
    BUNDLE=
    # OLD_NAME=rivet-welcome: the name it had before (its program, archives and tags), kept working.
    # OLD_BIN: its program then, when that wasn't the same name (Rivet Build's was `rivet`).
    # OLD_TITLE: what it was called then, for the notes of the release under its old tag.
    OLD_NAME=
    OLD_BIN=
    OLD_TITLE=
    # NO_FREEBSD=1: its release gets no FreeBSD download (utilities/lib/freebsd-release.sh makes
    # one for every other app; `freebsd = false` in its Cargo.toml's release table, or no FreeBSD
    # in its runs-on). Recap doesn't build there, and Greeter's setup doesn't find FreeBSD's
    # greetd. Softcore's is installed for everyone by its own install.sh, like its Linux download.
    NO_FREEBSD=
    case "${1:-files}" in
        files | rivet-files)
            APP_ID=files PKG=rivet-files BIN=rivet-files TITLE="Rivet Files" TAG_PREFIX=v DIST_NAME=rivet-files STABLE=1 ;;
        ftp | rivet-ftp)
            APP_ID=ftp TITLE="Rivet FTP" ;;
        notes | rivet-notes)
            APP_ID=notes TITLE="Rivet Notes" STABLE=1 ;;
        edit | rivet-edit)
            APP_ID=edit TITLE="Rivet Edit" STABLE=1 ;;
        terminal | term | rivet-terminal)
            APP_ID=terminal TITLE="Rivet Terminal" STABLE=1 ;;
        # Rivet Welcome before it was renamed: its old tags and archives are rivet-welcome (OLD_NAME), and each
        # release makes one of those too, for a Rivet Welcome to update itself into Rivet Manager.
        manager | rivet-manager | welcome | rivet-welcome)
            APP_ID=manager TITLE="Rivet Manager" OLD_NAME=rivet-welcome OLD_TITLE="Rivet Welcome" STABLE=1 ;;
        snip | rivet-snip)
            APP_ID=snip TITLE="Rivet Snip" ;;
        shell | rivet-shell)
            APP_ID=shell TITLE="Rivet Shell" ;;
        softcore)
            APP_ID=softcore TITLE=Softcore COMPOSITOR=1 ;;
        vice | rivet-vice)
            APP_ID=vice TITLE="Rivet Vice" ;;
        calendar | rivet-calendar)
            APP_ID=calendar TITLE="Rivet Calendar" ;;
        color | rivet-color)
            APP_ID=color TITLE="Rivet Color" ;;
        fetch | rivet-fetch | rivetfetch)
            APP_ID=fetch TITLE="Rivet Fetch" BIN=rivetfetch ;;
        # Programs for the terminal that live beside their crates, in crates/.
        icons | rivet-icons)
            APP_ID=icons TITLE="Rivet Icons" ;;
        cursors | rivet-cursors)
            APP_ID=cursors TITLE="Rivet Cursors" ;;
        longshot | rivet-longshot)
            APP_ID=longshot TITLE="Rivet Long Shot" ;;
        reader | rivet-reader)
            APP_ID=reader TITLE="Rivet Reader" STABLE=1 BUNDLE=pdfium ;;
        cinema | rivet-cinema)
            APP_ID=cinema TITLE="Rivet Cinema" ;;
        greeter | rivet-greeter)
            APP_ID=greeter TITLE="Rivet Greeter" STABLE=1 SYSTEM=1 NO_FREEBSD=1 ;;
        mail | rivet-mail)
            APP_ID=mail TITLE="Rivet Mail" HOLD=1 ;;
        contacts | rivet-contacts)
            APP_ID=contacts TITLE="Rivet Contacts" HOLD=1 ;;
        bookmarks | rivet-bookmarks)
            APP_ID=bookmarks TITLE="Rivet Bookmarks" HOLD=1 ;;
        recap | rivet-recap)
            APP_ID=recap TITLE="Rivet Recap" HOLD=1 NO_FREEBSD=1 ;;
        calc | rivet-calc)
            APP_ID=calc TITLE="Rivet Calc" HOLD=1 ;;
        gauge | rivet-gauge)
            APP_ID=gauge TITLE="Rivet Gauge" HOLD=1 ;;
        gaugectl)
            APP_ID=gaugectl TITLE=gaugectl HOLD=1 ;;
        diskjockey | rivet-diskjockey)
            APP_ID=diskjockey TITLE="Rivet Disk Jockey" HOLD=1 NO_FREEBSD=1 ;;
        # Installed for everyone (its PAM module, its user unit), and held back until the login
        # hand-off has run on real logins (docs/keyring.md).
        lockbox | rivet-lockbox)
            APP_ID=lockbox TITLE="Rivet Lockbox" SYSTEM=1 NO_FREEBSD=1 ;;
        # rivetctl before it was renamed: each release makes one under rivetctl's tag too, for a
        # rivetctl to update itself into it, and `rivetctl` goes on running it.
        tui | rivet-tui | ctl | rivetctl)
            APP_ID=tui TITLE="Rivet Manager TUI" OLD_NAME=rivetctl OLD_BIN=rivetctl OLD_TITLE=rivetctl STABLE=1 ;;
        # Rivet CLI before it was renamed, whose program was `rivet`.
        build | rivet-build | cli | rivet-cli)
            APP_ID=build TITLE="Rivet Build" OLD_NAME=rivet-cli OLD_BIN=rivet OLD_TITLE="Rivet CLI" ;;
        riveting)
            APP_ID=riveting TITLE="Riveting" HOLD=1 ;;
        *)
            echo "Unknown app: $1 (one of: $ALL_APPS)" >&2
            return 1 ;;
    esac
    # The rest follow from the name: apps/rivet-notes, package and program rivet-notes,
    # tags rivet-notes-vX.Y.Z, archives rivet-notes-X.Y.Z-ARCH-linux.tar.gz.
    if [ "$APP_ID" = gaugectl ]; then
        # Rivet Gauge for the terminal, its own name everywhere: apps/gaugectl, tags gaugectl-vX.Y.Z.
        PKG=gaugectl BIN=gaugectl DIST_NAME=gaugectl TAG_PREFIX=gaugectl-v
    elif [ "$APP_ID" = riveting ]; then
        # This program is `riveting`, not `rivet-riveting`.
        PKG=riveting BIN=riveting DIST_NAME=riveting TAG_PREFIX=riveting-v
    elif [ "$APP_ID" = softcore ]; then
        # Softcore keeps the names it had in its own repository: the program, the login screen's
        # session and the softcore-vX.Y.Z tags installed systems and its 0.1.0 release use.
        PKG=softcore BIN=softcore DIST_NAME=softcore TAG_PREFIX=softcore-v
    elif [ "$APP_ID" = icons ]; then
        PKG=rivet-icons BIN=rivet-icons DIST_NAME=rivet-icons TAG_PREFIX=rivet-icons-v
    elif [ "$APP_ID" = cursors ]; then
        # The crate is rivet-cursor; its program, downloads and tags are rivet-cursors.
        PKG=rivet-cursor BIN=rivet-cursors DIST_NAME=rivet-cursors TAG_PREFIX=rivet-cursors-v
    elif [ "$APP_ID" != files ]; then
        PKG=rivet-$APP_ID
        DIST_NAME=rivet-$APP_ID
        TAG_PREFIX=rivet-$APP_ID-v
        [ "$APP_ID" = fetch ] || BIN=rivet-$APP_ID
    fi
    APP=apps/rivet-$APP_ID
    [ "$APP_ID" = gaugectl ] && APP=apps/gaugectl
    [ "$APP_ID" = riveting ] && APP=apps/riveting
    [ "$APP_ID" = softcore ] && APP=apps/softcore
    [ "$APP_ID" = icons ] && APP=crates/rivet-icons
    [ "$APP_ID" = cursors ] && APP=crates/rivet-cursor
    # Rivet Shell is started by the compositor; what goes in the launcher is its Settings window.
    DESKTOP=$DIST_NAME.desktop
    [ "$APP_ID" = shell ] && DESKTOP=rivet-shell-settings.desktop
    # A daemon started with the session: no launcher entry.
    [ "$APP_ID" = lockbox ] && DESKTOP=
    # A program for the terminal (rivetfetch, rivet-tui, gaugectl) gets no launcher entry when installed,
    # and neither does the login screen (greetd starts Rivet Greeter) or the keyring (the session does).
    LAUNCHER=1
    case "$APP_ID" in fetch | icons | cursors | greeter | tui | gaugectl | build | softcore | lockbox) LAUNCHER= ;; esac
    # The glibc the release program is linked for. Rivet Shell and Rivet Greeter link
    # libxkbcommon themselves (their keyboard handling, rivet-lockscreen's for the greeter), and Ubuntu 22.04's libxkbcommon needs glibc 2.33; the others load it
    # at run time and keep 2.31 (ensure-zigbuild.sh). Both run on Ubuntu 22.04 and Debian 12.
    LINK_GLIBC=
    case "$APP_ID" in shell | greeter) LINK_GLIBC=2.33 ;; esac
    return 0
}

# The selected app's package in a packaging folder (package_name packaging/arch): its own name,
# or for a renamed app with no release under the new name yet, the one it had before, which its
# package keeps until that release.
package_name() {
    if [ -n "$OLD_NAME" ] && [ ! -d "$1/$DIST_NAME" ] && [ -d "$1/$OLD_NAME" ]; then echo "$OLD_NAME"; else echo "$DIST_NAME"; fi
}

# Whether the package names in $1, one per line, bring the selected app's package $2: by that name,
# or by the one it had before a rename, which the package under the new name provides.
brings_package() {
    printf '%s\n' "$1" | grep -qx "$2" || { [ -n "$OLD_NAME" ] && printf '%s\n' "$1" | grep -qx "$OLD_NAME"; }
}

# The app a release tag belongs to: "rivet-notes-v0.4.1" -> notes, "v0.10.0" -> files.
app_of_tag() {
    for a in $ALL_APPS; do
        (
            app_select "$a"
            v=${1#"$TAG_PREFIX"}
            if [ "$v" != "$1" ]; then case "$v" in [0-9]*) echo "$APP_ID" ;; esac; fi
        )
    done | head -n 1
}

# The first screenshot in a README (one from docs/screenshots), as a Markdown picture at a release
# tag, for the top of that release's notes: release_shot apps/rivet-notes/README.md rivet-notes-v0.4.2
release_shot() {
    line=$(grep -m1 -E '^!\[[^]]*\]\([^)]*docs/screenshots/[^)]+\)' "$1") || {
        echo "$1 has no screenshot from docs/screenshots to open the release notes with." >&2
        return 1
    }
    printf '%s\n\n' "$line" | sed -E "s#\]\([^)]*docs/screenshots/#](https://raw.githubusercontent.com/rivetsoft/apps/$2/docs/screenshots/#"
}

# The invite to Rivetsoft's Discord server, which never expires.
DISCORD_URL=https://discord.gg/MJ39vuUZ6u

# The line that ends every release's notes: release_follow >> NOTES
release_follow() {
    printf '\n%s\n' "Follow along: [Discord]($DISCORD_URL) · [Bluesky](https://bsky.app/profile/rivetsoft.org) · [X](https://x.com/rivetsoft) · [YouTube](https://www.youtube.com/@rivetsoft)"
}

# Puts in DIR what a release archive holds beside the program and its libraries, on every system:
# the desktop file, icons, README, changelog, licenses and install.sh. stage_files DIR
stage_files() {
    # Rivet Lockbox: its install.sh, with the unit, D-Bus and portal files it puts in place (its
    # PAM module is staged by release-app.sh, built beside the program).
    if [ "$APP_ID" = lockbox ]; then
        cp "$APP/install.sh" "$APP/data/rivet-lockbox.service" "$APP/data/org.rivetsoft.Lockbox1.service" "$APP/data/rivet-lockbox.portal" "$APP/README.md" "$APP/CHANGELOG.md" LICENSE-MIT LICENSE-APACHE "$1/"
        chmod +x "$1/install.sh"
        return
    fi
    if [ "$APP_ID" = files ]; then
        cp "$APP/data/rivet-files.desktop" "$APP/data/rivet-files.svg" utilities/lib/install.sh "$APP/README.md" "$APP/CHANGELOG.md" LICENSE-MIT LICENSE-APACHE "$1/"
        cp -r "$APP/data/icons" "$1/icons"
        return
    fi
    cp "$APP/data/$DESKTOP" "$APP/data/$DIST_NAME.svg" "$APP/README.md" "$APP/CHANGELOG.md" LICENSE-MIT LICENSE-APACHE "$1/"
    if [ -f "$APP/data/$DIST_NAME-modern.svg" ]; then cp "$APP/data/$DIST_NAME-modern.svg" "$1/"; fi
    # Plugins that come with the program (Rivet Shell). install.sh puts them where the shell looks.
    if [ -d "$APP/data/plugins" ]; then
        mkdir -p "$1/plugins"
        cp -a "$APP/data/plugins/." "$1/plugins/"
    fi
    if [ -n "$SYSTEM" ]; then
        cp "$APP/install.sh" "$1/install.sh"
    else
        sed "s/@BIN@/$BIN/g; s/@TITLE@/$TITLE/g; s/@LAUNCHER@/$LAUNCHER/g; s/@OLD_BIN@/$OLD_BIN/g" utilities/lib/install-app.sh > "$1/install.sh"
    fi
    chmod +x "$1/install.sh"
}

# The app's version, from its Cargo.toml.
app_version() {
    sed -n 's/^version = "\(.*\)"/\1/p' "$APP/Cargo.toml" | head -1
}

# What's said when a held app is asked to be released.
held_message() {
    echo "$TITLE is held back from release (HOLD=1 on its line in utilities/lib/apps.sh). Remove HOLD=1 from that line to release it."
}

# Stop here when the selected app is held. An edge build isn't a release: edge.sh runs the
# release scripts with RIVET_EDGE_BUILD=1, and checks EDGE_WHILE_HELD itself.
refuse_held() {
    if [ -n "$HOLD" ] && [ -z "${RIVET_EDGE_BUILD:-}" ]; then
        held_message >&2
        exit 1
    fi
}

# Does the selected app get nightly edge builds? Not when it's held, unless EDGE_WHILE_HELD=1,
# and not Softcore or an app installed for everyone (SYSTEM=1).
edge_ok() {
    [ -z "$COMPOSITOR" ] && [ -z "$SYSTEM" ] && { [ -z "$HOLD" ] || [ -n "$EDGE_WHILE_HELD" ]; }
}

# The folders an app is built from: its own, every crate it uses all the way down, and the
# workspace's Cargo.toml and Cargo.lock. Run from the repository root.
app_paths() {
    root=$(pwd -P) todo=$APP seen=
    while [ -n "$todo" ]; do
        d=${todo%% *}
        if [ "$d" = "$todo" ]; then todo=; else todo=${todo#* }; fi
        case " $seen " in *" $d "*) continue ;; esac
        seen="$seen $d"
        for c in $(sed -n 's/.*path *= *"\(\.\.\/[^"]*\)".*/\1/p' "$d/Cargo.toml"); do
            todo="$todo $(cd "$d/$c" && pwd -P | sed "s|^$root/||")"
        done
        todo=${todo# }
    done
    echo $seen Cargo.toml Cargo.lock
}

# Is this word an app name? (For commands that take one first.)
is_app() {
    case "$1" in
        "" | -*) return 1 ;;
    esac
    (app_select "$1") 2>/dev/null
}
