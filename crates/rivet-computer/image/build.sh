#!/bin/sh
# Builds the Rivet programs of a Rivet computer into OUT, run by the image's build stages
# (Containerfile, made from contents):
#
#   RELEASES="softcore=0.4.0 …" build.sh release APPS_SH OUT ENTRY…
#       each from the source of the release RELEASES names for it (releases.py reads them from
#       the [rivet] repository's database): GitHub's archive of its release tag, the same one
#       [rivet]'s package of it is built from. Tags and bundled libraries come from APPS_SH
#       (utilities/lib/apps.sh). Writes OUT/etc/rivet-computer-releases: "package version" a line.
#   build.sh commit OUT ENTRY…
#       each from the checkout in the current folder: the computer's own programs, and apps held
#       back from release.
#
# An ENTRY is KIND:PACKAGE:DIR:PROGRAM, KIND being app, console or session, and DIR the package's
# folder from the top of the repository. Apps bring their icons, and apps with a window their
# launcher entries.
set -eu

mode=$1
shift
if [ "$mode" = release ]; then
    apps_sh=$1
    shift
fi
out=$1
shift
target=${CARGO_TARGET_DIR:-target}

mkdir -p "$out/usr/local/bin" "$out/usr/local/share/applications" "$out/usr/local/share/icons/hicolor/scalable/apps" "$out/etc"

field() {
    printf '%s\n' "$1" | cut -d : -f "$2"
}

# install SOURCE ENTRY: the program, and an app's icons and launcher entries, from SOURCE.
install_entry() {
    kind=$(field "$2" 1) dir=$(field "$2" 3) program=$(field "$2" 4)
    install -s -m 755 "$target/release/$program" "$out/usr/local/bin/"
    [ "$kind" != session ] || return 0
    if [ "$kind" = app ]; then
        cp "$1/$dir"/data/*.desktop "$out/usr/local/share/applications/"
    fi
    cp "$1/$dir"/data/*.svg "$out/usr/local/share/icons/hicolor/scalable/apps/"
    if [ -d "$1/$dir/data/icons" ]; then cp -r "$1/$dir/data/icons/." "$out/usr/local/share/icons/"; fi
}

case "$mode" in
    release)
        if [ -z "${RELEASES:-}" ]; then
            echo "RELEASES is empty. Build with --build-arg RELEASES=\"\$(python3 crates/rivet-computer/image/releases.py)\"." >&2
            exit 1
        fi
        work=$(mktemp -d)
        : >"$work/releases"
        for entry in "$@"; do
            package=$(field "$entry" 2) program=$(field "$entry" 4)
            version=$(printf '%s\n' $RELEASES | sed -n "s/^$package=//p")
            if [ -z "$version" ]; then
                echo "RELEASES has no version of $package. Is it in the [rivet] repository?" >&2
                exit 1
            fi
            # A release from before its app was renamed has its tag under the old name.
            tag=$(. "$apps_sh" && app_select "$package" && { [ "$package" != "$OLD_NAME" ] || TAG_PREFIX=$OLD_NAME-v; } && printf '%s' "$TAG_PREFIX$version")
            bundle=$(. "$apps_sh" && app_select "$package" && printf '%s' "$BUNDLE")
            echo "Building $package $version from $tag"
            src=$work/$package
            mkdir -p "$src"
            curl -fsSL --proto '=https' --retry 3 "https://github.com/rivetsoft/apps/archive/refs/tags/$tag.tar.gz" | tar -xz -C "$src" --strip-components=1
            # The archive's files keep their commit times, and cargo tells one release's crates
            # from another's built in the same target folder by those times alone: make them new,
            # as [rivet]'s PKGBUILDs do.
            find "$src" -type f -exec touch {} +
            (cd "$src" && cargo build --release --locked -p "$package")
            install_entry "$src" "$entry"
            # Libraries the release carries beside the program (Rivet Reader's PDFium), where the
            # program looks for them: lib/PROGRAM above its folder.
            if [ "$bundle" = pdfium ]; then
                sh "$src/utilities/lib/pdfium.sh" "$out/usr/local/lib/$program" "$out/usr/local/share/licenses/$package/pdfium"
            fi
            echo "$package $version" >>"$work/releases"
            rm -rf "$src"
        done
        LC_ALL=C sort "$work/releases" >"$out/etc/rivet-computer-releases"
        rm -rf "$work"
        ;;
    commit)
        packages=
        for entry in "$@"; do packages="$packages -p $(field "$entry" 2)"; done
        # shellcheck disable=SC2086
        [ -z "$packages" ] || cargo build --release --locked $packages
        for entry in "$@"; do install_entry . "$entry"; done
        ;;
    *)
        echo "usage: build.sh release APPS_SH OUT ENTRY… | build.sh commit OUT ENTRY…" >&2
        exit 2
        ;;
esac
