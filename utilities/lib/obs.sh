#!/bin/sh
# The packages on the openSUSE Build Service (OBS): Debian 13, Ubuntu 24.04 and 26.04 from
# packaging/debian, openSUSE Tumbleweed from the Fedora specs in packaging/fedora (docs/obs.md).
#
#   utilities/rivet-dev obs-source PKG [OUTDIR]   everything OBS builds PKG from, in OUTDIR
#
# OUTDIR gets the spec, the .dsc and the tarballs both share: the release tag's archive as
# PKG_VERSION.orig.tar.gz (checked against packaging/fedora/PKG/sources), its crates as
# PKG_VERSION.orig-vendor.tar.xz (and PDFium as orig-pdfium-* for Reader), and the debian/
# folder as PKG_VERSION-1.debian.tar.xz. rivetsoft-desktop and rivet-wallpapers, which have no
# tag, get their files from packaging/arch (the spec's "# rivet-files:" line) as their orig
# tarball. Nothing in it is signed: OBS builds and signs the packages.
#
# The OBS workflow (.github/workflows/obs.yml) packs OUTDIR as PKG.tar on the obs-sources release
# and asks OBS to fetch it: each OBS package's _service (packaging/obs/_service) downloads it
# and unpacks it. OBS_FROM=REF packs that commit instead of the tag, like FEDORA_FROM;
# OBS_KEEP=1 keeps the tarballs OUTDIR already has and writes the rest again (for a change
# to packaging/debian alone).
set -eu
RIVET_PACKAGING_LIB=1
. "$(CDPATH= cd -- "$(dirname "$0")" && pwd)/fedora.sh"

# tar, packed the same way each time: sorted, owned by root, dated 2026-01-01.
det_tar() {
    tar --sort=name --mtime=@1767225600 --owner=0 --group=0 --numeric-owner "$@"
}

# The .dsc for the files given, from debian/control and debian/changelog in $1.
write_dsc() {
    d=$1 out=$2
    shift 2
    src=$(sed -n 's/^Source: //p' "$d/control")
    dver=$(sed -n '1s/^[^ ]* (\([^)]*\)).*/\1/p' "$d/changelog")
    bins=$(sed -n 's/^Package: //p' "$d/control" | paste -sd, - | sed 's/,/, /g')
    archs=$(sed -n 's/^Architecture: //p' "$d/control" | tr ' ' '\n' | awk '!seen[$0]++' | paste -sd' ' -)
    # Build-Depends, with its continuation lines.
    bdeps=$(awk '/^Build-Depends:/{f=1;sub(/^Build-Depends: */,"");printf "%s",$0;next} f&&/^[ \t]/{printf " %s",$0;next} {f=0}' "$d/control")
    {
        echo "Format: 3.0 (quilt)"
        echo "Source: $src"
        echo "Binary: $bins"
        echo "Architecture: $archs"
        echo "Version: $dver"
        sed -n -e 's/^Maintainer: /Maintainer: /p' -e 's/^Homepage: /Homepage: /p' -e 's/^Standards-Version: /Standards-Version: /p' "$d/control" | head -n 3
        echo "Build-Depends: $bdeps"
        echo "Package-List:"
        awk '/^Package:/{p=$2;s=d} /^Section:/{s=$2;if(!p)d=s} /^Architecture:/&&p{a=$0;sub(/^Architecture: */,"",a);gsub(/ /,",",a);print " " p " deb " s " optional arch=" a}' "$d/control"
        echo "Checksums-Sha256:"
        for f in "$@"; do echo " $(sha256sum "$out/$f" | cut -d' ' -f1) $(stat -c %s "$out/$f") $f"; done
        echo "Files:"
        for f in "$@"; do echo " $(md5sum "$out/$f" | cut -d' ' -f1) $(stat -c %s "$out/$f") $f"; done
        # OBS adds its build count to the Debian revision, so a rebuild is an upgrade.
        echo "OBS-DCH-RELEASE: 1"
    } > "$out/${src}_$dver.dsc"
}

source_pkg() {
    pkg=$1 out=$2
    spec=packaging/fedora/$pkg/$pkg.spec
    deb=packaging/debian/$pkg
    [ -f "$spec" ] || { echo "No $spec." >&2; exit 1; }
    [ -f "$deb/control" ] || { echo "No $deb/control: run utilities/rivet-dev deb-source." >&2; exit 1; }
    grep -q "isn't out yet" "$spec" && [ -z "${OBS_FROM:-}" ] && { echo "$pkg isn't released yet (OBS_FROM=REF packs a commit)." >&2; exit 1; }
    mkdir -p "$out"
    out=$(cd "$out" && pwd)
    if [ -n "${OBS_KEEP:-}" ]; then
        find "$out" -maxdepth 1 -type f ! -name '*.orig.tar.*' ! -name '*.orig-*.tar.*' -delete
    else
        rm -f "$out"/*
    fi
    ver=$(sed -n 's/^Version: *//p' "$spec" | head -n 1)
    dver=$(sed -n '1s/^[^ ]* (\([^)]*\)).*/\1/p' "$deb/changelog")
    [ "${dver%-*}" = "$ver" ] || { echo "$deb is at $dver and $spec at $ver: run utilities/rivet-dev deb-source." >&2; exit 1; }
    files=
    cp -p "$spec" "$out/"
    # openSUSE's rpmlint settings for the package, when it has them.
    [ ! -f "packaging/obs/$pkg-rpmlintrc" ] || cp -p "packaging/obs/$pkg-rpmlintrc" "$out/"
    if grep -q '^Source0: *https://github.com/rivetsoft/apps/archive/' "$spec"; then
        orig=${pkg}_$ver.orig.tar.gz
        tag=$(sed -n 's/^%global tag //p' "$spec")
        top=$(sed -n 's/^%global top //p' "$spec")
        if [ -n "${OBS_KEEP:-}" ] && [ -s "$out/$orig" ]; then
            :
        elif [ -n "${OBS_FROM:-}" ]; then
            echo "Packing $OBS_FROM as $top (OBS_FROM)…"
            git archive --format=tar.gz --prefix="$top/" "$OBS_FROM" > "$out/$orig"
        else
            echo "Fetching $tag…"
            curl -fsSL --proto '=https' --retry 3 -o "$out/$orig" "https://github.com/rivetsoft/apps/archive/refs/tags/$tag.tar.gz"
            want=$(sed -n "s/^SHA256 ($orig) = //p" "packaging/fedora/$pkg/sources")
            [ -n "$want" ] || { echo "packaging/fedora/$pkg/sources has no sha256 for $orig." >&2; exit 1; }
            echo "$want  $out/$orig" | sha256sum -c --quiet - || { echo "$orig isn't what packaging/fedora/$pkg/sources says." >&2; exit 1; }
        fi
        files="$orig"
        [ -n "${OBS_KEEP:-}" ] && [ -s "$out/${pkg}_$ver.orig-vendor.tar.xz" ] || vendor "$out/$orig" "$out/${pkg}_$ver.orig-vendor.tar.xz"
        files="$files ${pkg}_$ver.orig-vendor.tar.xz"
        # Reader's PDFium, one component for each architecture.
        for a in x64 arm64; do
            url=$(sed -n "s/^Source[0-9]*: *\(https:[^ ]*pdfium-linux-$a.tgz\)#.*/\1/p" "$spec")
            [ -n "$url" ] || continue
            f=${pkg}_$ver.orig-pdfium-$a.tar.gz
            [ -n "${OBS_KEEP:-}" ] && [ -s "$out/$f" ] && { files="$files $f"; continue; }
            curl -fsSL --proto '=https' --retry 3 -o "$out/$f" "$url"
            want=$(sed -n "s/^SHA256 ($f) = //p" "packaging/fedora/$pkg/sources")
            echo "$want  $out/$f" | sha256sum -c --quiet - || { echo "$f isn't what packaging/fedora/$pkg/sources says." >&2; exit 1; }
            files="$files $f"
        done
    else
        # Written by hand: the files its spec names, beside the spec and in its rivet-files folders.
        orig=${pkg}_$ver.orig.tar.xz
        stage=$(mktemp -d)
        mkdir "$stage/$pkg-$ver"
        for d in $(sed -n 's/^# rivet-files: //p' "$spec"); do cp -p "$d"/* "$stage/$pkg-$ver/"; done
        for f in $(sed -n 's/^Source[0-9]*: *\([^ ]*\)$/\1/p' "$spec"); do cp -p "$stage/$pkg-$ver/$f" "$out/$f"; done
        det_tar -C "$stage" -cf - "$pkg-$ver" | xz -T1 -6 > "$out/$orig"
        rm -rf "$stage"
        files="$orig"
    fi
    # The debian/ folder.
    stage=$(mktemp -d)
    cp -rp "$deb" "$stage/debian"
    det_tar -C "$stage" -cf - debian | xz -T1 -6 > "$out/${pkg}_$dver.debian.tar.xz"
    rm -rf "$stage"
    files="$files ${pkg}_$dver.debian.tar.xz"
    write_dsc "$deb" "$out" $files
    echo "$out: $pkg $dver"
    ls -1 "$out"
}

cmd=${1:-}
[ $# -gt 0 ] && shift
case "$cmd" in
    source) [ $# -ge 1 ] || { echo "usage: utilities/lib/obs.sh source PKG [OUTDIR]" >&2; exit 2; }
        source_pkg "$1" "${2:-dist/obs/$1}" ;;
    *) echo "usage: utilities/lib/obs.sh source PKG [OUTDIR]" >&2; exit 2 ;;
esac
