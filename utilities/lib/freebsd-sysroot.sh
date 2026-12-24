#!/bin/sh
# FreeBSD 15's headers and pkg-config files for the compositor's libraries, from FreeBSD's own
# packages, so `cargo check --target x86_64-unknown-freebsd` can run Softcore's build scripts on
# Linux (ci.yml's FreeBSD cross-check). Nothing is linked against it.
#
#   sh utilities/lib/freebsd-sysroot.sh DIR      then, as it prints:
#   export PKG_CONFIG_SYSROOT_DIR=DIR PKG_CONFIG_LIBDIR=DIR/usr/local/libdata/pkgconfig PKG_CONFIG_ALLOW_CROSS=1
set -eu
DIR=${1:?where: sh utilities/lib/freebsd-sysroot.sh DIR}
REPO=https://pkg.freebsd.org/FreeBSD:15:amd64/latest
# With what their pkg-config files ask for in turn (basu, epoll-shim, libffi).
PACKAGES="wayland libinput libudev-devd seatd basu libepoll-shim libffi mesa-libs libglvnd libdrm libxkbcommon libdisplay-info"
mkdir -p "$DIR"
DIR=$(cd "$DIR" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
curl -sSfL "$REPO/packagesite.pkg" -o "$work/packagesite.pkg"
tar -xf "$work/packagesite.pkg" -C "$work" packagesite.yaml
# Each line is one package, as JSON: its name and where it is.
python3 -I - "$work/packagesite.yaml" $PACKAGES > "$work/paths" <<'PY'
import json, sys
want = set(sys.argv[2:])
found = {}
for line in open(sys.argv[1]):
    p = json.loads(line)
    if p["name"] in want:
        found[p["name"]] = p["repopath"]
missing = want - found.keys()
if missing:
    sys.exit("not in FreeBSD's packages: " + " ".join(sorted(missing)))
print("\n".join(found.values()))
PY
while read -r path; do
    curl -sSfL "$REPO/$path" -o "$work/package.pkg"
    tar -xf "$work/package.pkg" -C "$DIR" --wildcards '/usr/local/include/*' '/usr/local/libdata/pkgconfig/*' 2>/dev/null ||
        tar -xf "$work/package.pkg" -C "$DIR" --wildcards '/usr/local/libdata/pkgconfig/*'
done < "$work/paths"
ls "$DIR/usr/local/libdata/pkgconfig"
echo "export PKG_CONFIG_SYSROOT_DIR=$DIR PKG_CONFIG_LIBDIR=$DIR/usr/local/libdata/pkgconfig PKG_CONFIG_ALLOW_CROSS=1"
