#!/bin/bash
# The portable release check for one or more apps, as CI runs it (ci.yml): each app's AppImage and
# archive built as its release would be, then started and installed on this system.
#
#   utilities/lib/portable-check.sh deps APP...      compile the crates those apps are
#                                                    built from, into target/
#   utilities/lib/portable-check.sh APP...           check them, several at a time
#   utilities/lib/portable-check.sh one APP          check one, in this target folder
#
# Each app is built by a cargo command of its own, never several in one: cargo merges the optional
# features of what one command builds, so an app would get crates with features its release, built
# alone, doesn't have. What the apps share is the compiled crates.
#
# An app's last step, where the whole program is optimized and linked, is most of its build and
# uses one processor, so apps are checked side by side, one lane per processor (LANES). Cargo lets
# one command at a time into a target folder, so each lane has its own, a copy of target/. A
# failed app is named and the rest carry on.
#
# Apps linked for different glibc versions (LINK_GLIBC in apps.sh) don't belong in one call: cargo
# would compile every crate again at each change from one to the other.
set -euo pipefail
cd "$(dirname "$0")/../.."
# Plain words, which the logs are searched for below.
export CARGO_TERM_COLOR=never
. ./utilities/lib/apps.sh

# Everything those apps are built from but the apps themselves, each crate once: the wrapper refuses
# a program that isn't a build script. (RUSTC_WRAPPER isn't part of what cargo compares to decide
# whether a crate is still good, so the builds that follow use these.) A crate that fails here fails
# again, with its message, in the app's own check.
deps() {
    wrapper=$(mktemp)
    cat > "$wrapper" <<'EOF'
#!/bin/sh
case " $* " in
    *" --crate-name build_script_"* | *" --crate-name ___ "*) ;;
    *" --crate-type bin "*) exit 1 ;;
esac
exec "$@"
EOF
    chmod +x "$wrapper"
    for app in "$@"; do
        app_select "$app"
        RUSTC_WRAPPER=$wrapper RIVET_KEEP_GOING=1 RIVET_PKG=$PKG RIVET_BIN=$BIN RIVET_GLIBC_LINK=$LINK_GLIBC \
            ./utilities/lib/portable-build.sh 2>&1 | grep '^ *Compiling' || true
    done
    rm -f "$wrapper"
}

# One app, in full. What fails ends it.
one() {
    app_select "$1"
    case " $ALL_APPS " in *" $APP_ID "*) ;; *) echo "$APP_ID isn't in ALL_APPS"; return 1 ;; esac
    version=$(app_version)
    rivet-build bundle "$APP_ID" --format appimage
    bin=$(RIVET_PKG=$PKG RIVET_BIN=$BIN rivet-build portable-bin)
    rivet-build check-glibc --max 2.35 "$bin"
    "$bin" --version | grep -qF "$version"
    # Calendar and Mail sign in to Google with Rivet's client, built in from the repository's secrets.
    case $APP_ID in calendar | mail)
        [ -z "${RIVET_GOOGLE_CLIENT_ID:-}" ] || grep -qaF "$RIVET_GOOGLE_CLIENT_ID" "$bin" || { echo "the build has no Google client ID"; return 1; } ;;
    esac
    image=$PWD/dist/$(echo "$TITLE" | tr ' ' _)-$version-$(uname -m).AppImage
    # No FUSE on a runner: unpack the payload and run it.
    APPIMAGE_EXTRACT_AND_RUN=1 "$image" --version | grep -qF "$version"

    tmp=$(mktemp -d)
    # The release archive, unpacked and installed as a person would. Rivet Greeter's is installed
    # as root, in its own check below.
    if [ -z "$SYSTEM" ]; then
        stage=$tmp/$DIST_NAME-$version
        mkdir -p "$stage" "$tmp/unpacked"
        strip -o "$stage/$BIN" "$bin"
        [ "$BUNDLE" != pdfium ] || sh utilities/lib/pdfium.sh "$stage/lib/$BIN" "$stage/licenses/pdfium"
        stage_files "$stage"
        tar -C "$tmp" -czf "$tmp/app.tar.gz" "$DIST_NAME-$version"
        tar -xzf "$tmp/app.tar.gz" -C "$tmp/unpacked"
        (cd "$tmp/unpacked/$DIST_NAME-$version" && HOME=$tmp XDG_BIN_HOME=$tmp/bin XDG_DATA_HOME=$tmp/share sh ./install.sh)
        "$tmp/bin/$BIN" --version | grep -qF "$version"
    fi

    case $APP_ID in
        # As a person installs it: its install.sh as root, the folder --setup makes, a wallpaper
        # left with sync, the login screen drawn, and --uninstall.
        greeter) sh utilities/lib/greeter-e2e.sh "$bin" ;;
        # PDFium, which its AppImage carries beside the program (BUNDLE=pdfium in apps.sh): it's
        # there, with its licenses, and loads here.
        reader)
            (
                cd "$tmp"
                "$image" --appimage-extract > /dev/null
                test -s squashfs-root/usr/lib/rivet-reader/libpdfium.so
                test -s squashfs-root/usr/share/licenses/rivet-reader/pdfium/pdfium-binaries.txt
                python3 -c 'import ctypes, sys; ctypes.CDLL(sys.argv[1]).FPDF_InitLibrary()' squashfs-root/usr/lib/rivet-reader/libpdfium.so
            ) ;;
        files)
            "$bin" --help | grep -q -- '--measure'
            "$bin" --help | grep -q -- '--bench'
            "$bin" --bench "$PWD"
            APPIMAGE_EXTRACT_AND_RUN=1 "$image" --help | grep -q -- '--export-icons' ;;
    esac
    rm -rf "$tmp"
}

# Takes the next app nobody has, until there's none.
lane() {
    dir=$1
    shift
    [ "$dir" = "$PWD/target" ] || cp -a --reflink=auto target "$dir"
    for app in "$@"; do
        mkdir "$state/$app" 2> /dev/null || continue
        start=$SECONDS code=0
        CARGO_TARGET_DIR=$dir timeout "${APP_TIMEOUT:-30m}" "$0" one "$app" > "$state/$app/log" 2>&1 || code=$?
        echo "$((SECONDS - start))" > "$state/$app/seconds"
        echo "$code" > "$state/$app/code"
        # One app's output at a time.
        (
            flock 9
            echo "::group::$app: $([ "$code" = 0 ] && echo passed || echo "FAILED ($code)") in $((SECONDS - start)) s"
            cat "$state/$app/log"
            echo "::endgroup::"
            # A job's log needs a sign-in to read, a check's annotations don't.
            [ "$code" = 0 ] || echo "::error title=Portable release ($app)::$([ "$code" = 124 ] && echo "Stopped after ${APP_TIMEOUT:-30m}. ")$(grep -vE '^ *(Blocking|Compiling) ' "$state/$app/log" | tail -n 25 | head -c 3500 | sed 's/%/%25/g' | sed ':a;N;$!ba;s/\n/%0A/g')"
        ) 9> "$state/lock"
    done
    [ "$dir" = "$PWD/target" ] || rm -rf "$dir"
}

case "${1:?usage: portable-check.sh [deps | one] APP...}" in
    deps)
        shift
        deps "$@"
        ;;
    one) one "$2" ;;
    *)
        state=$(mktemp -d)
        # Fetched once here, not by every lane at the same moment.
        (ROOT=$PWD && . ./utilities/lib/ensure-zigbuild.sh && ./utilities/lib/bundle-runtime-libs.sh "$state/libs")
        mkdir -p target dist/lanes
        lanes=${LANES:-$(nproc)}
        [ "$lanes" -le $# ] || lanes=$#
        if [ "$lanes" = 1 ]; then
            lane "$PWD/target" "$@"
        else
            for n in $(seq "$lanes"); do lane "$PWD/dist/lanes/$n" "$@" & done
            wait
        fi
        failed=
        summary=${GITHUB_STEP_SUMMARY:-/dev/null}
        printf '| App | Portable release | Seconds |\n| --- | --- | --- |\n' >> "$summary"
        for app in "$@"; do
            [ "$(cat "$state/$app/code" 2> /dev/null)" = 0 ] && result=passed || { result=FAILED; failed="$failed $app"; }
            line="$app | $result | $(cat "$state/$app/seconds" 2> /dev/null || echo -)"
            echo "$line"
            echo "| $line |" >> "$summary"
        done
        rm -rf "$state"
        [ -z "$failed" ] || { echo "Failed:$failed"; exit 1; }
        ;;
esac
