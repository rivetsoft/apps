#!/bin/sh
# Makes a fresh Debian (12 or later) or Ubuntu (24.04 or later) machine into a Rivet computer at
# version 10: the same packages and Rivet apps as the container image, and the same
# /etc/rivet-computer-version. Made from contents and version beside it by
# `RIVET_COMPUTER_REGENERATE=1 cargo test -p rivet-computer image`: change those, not this file.
#
# Run it as root, from cloud-init or over SSH. Once it has run, running it again changes nothing.
# The apps aren't compiled here: they're taken from the last layer of the published image at this
# version, which is checked against its digest. Nothing here listens on a port.
#
# RIVET_COMPUTER_REGISTRY (https://ghcr.io) and RIVET_COMPUTER_REPOSITORY (rivetsoft/rivet-computer)
# name another registry and image.
set -eu

version=10
registry=${RIVET_COMPUTER_REGISTRY:-https://ghcr.io}
repository=${RIVET_COMPUTER_REPOSITORY:-rivetsoft/rivet-computer}
programs="rivet-notes rivet-files rivet-edit rivet-calendar rivet-terminal rivet-ftp rivet-snip rivet-vice rivet-color rivet-longshot rivet-reader rivet-cinema rivet-tui rivetfetch rivet-build rivet-bookmarks softcore rivet-shell rivet-computer-session"
packages="ca-certificates curl wget git less nano procps python3 python3-pip python3-venv unzip xz-utils file jq shared-mime-info fontconfig fonts-dejavu-core hicolor-icon-theme dbus-daemon libgl1-mesa-dri libegl1 libegl-mesa0 libgles2 libgbm1 libwayland-client0 libwayland-server0 libwayland-egl1 libwayland-cursor0 libxkbcommon0 xkb-data libseat1 libinput10 libpipewire-0.3-0 libpam0g openssh-client libarchive-tools zip libmpv2 ffmpeg fonts-noto-core"
browser="chromium"

say() { printf 'rivet-computer: %s\n' "$*" >&2; }

if [ "$(id -u)" != 0 ]; then
    say "Run this as root."
    exit 1
fi

current=1
[ "$(cat /etc/rivet-computer-version 2>/dev/null || true)" = "$version" ] || current=0
for program in $programs; do
    [ -x "/usr/local/bin/$program" ] || current=0
done
if [ "$current" = 1 ]; then
    say "This machine is a Rivet computer at version $version already."
    exit 0
fi

export DEBIAN_FRONTEND=noninteractive
apt-get update
# shellcheck disable=SC2086
apt-get install -y --no-install-recommends $packages
# The web browser comes from the system's own archive, which keeps it patched. A system with no
# package by that name goes without, and the browser tools say the computer has no web browser.
if [ -n "$browser" ] && ! apt-get install -y --no-install-recommends "$browser"; then
    say "There's no $browser package for this system, so this computer has no web browser."
fi
# The plain user the Rivet's programs run as, which a provider may have made already.
id -u rivet >/dev/null 2>&1 || useradd --uid 1000 --user-group --home-dir /home/rivet --shell /bin/bash rivet || useradd --user-group --home-dir /home/rivet --shell /bin/bash rivet

arch=$(dpkg --print-architecture)
case "$arch" in
    amd64 | arm64) ;;
    *)
        say "There's no Rivet computer image for $arch."
        exit 1
        ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# A registry that wants a token for pulling gives one to anyone for a public image.
token=$(curl -fsS "$registry/token?scope=repository:$repository:pull" 2>/dev/null | jq -r '.token // empty' 2>/dev/null || true)

get() {
    if [ -n "$token" ]; then
        curl -fsSL --retry 3 -H "Authorization: Bearer $token" -H "Accept: $2" -o "$3" "$registry/v2/$repository/$1"
    else
        curl -fsSL --retry 3 -H "Accept: $2" -o "$3" "$registry/v2/$repository/$1"
    fi
}

one="application/vnd.oci.image.manifest.v1+json,application/vnd.docker.distribution.manifest.v2+json"
get "manifests/$version" "application/vnd.oci.image.index.v1+json,application/vnd.docker.distribution.manifest.list.v2+json,$one" "$work/index.json"
digest=$(jq -r --arg arch "$arch" '.manifests[]? | select(.platform.os == "linux" and .platform.architecture == $arch) | .digest' "$work/index.json" | head -n 1)
if [ -n "$digest" ]; then
    get "manifests/$digest" "$one" "$work/manifest.json"
else
    cp "$work/index.json" "$work/manifest.json"
fi
get "blobs/$(jq -r '.config.digest' "$work/manifest.json")" "*/*" "$work/config.json"
if [ "$(jq -r '.architecture' "$work/config.json")" != "$arch" ]; then
    say "The Rivet computer image at version $version has nothing for $arch."
    exit 1
fi

# Rivet's own files are all in one layer, near the end; the layers before it are Debian's.
found=""
for layer in $(jq -r '.layers[].digest' "$work/manifest.json" | tac); do
    get "blobs/$layer" "*/*" "$work/layer"
    if [ "sha256:$(sha256sum "$work/layer" | cut -d ' ' -f 1)" != "$layer" ]; then
        say "A layer of the Rivet computer image didn't match its digest, so nothing was installed."
        exit 1
    fi
    if tar -tzf "$work/layer" | grep -Eq '^(\./)?etc/rivet-computer-version$'; then
        found=$layer
        break
    fi
done
if [ -z "$found" ]; then
    say "The Rivet computer image at version $version has no Rivet apps in it."
    exit 1
fi
mkdir "$work/root"
tar -xzf "$work/layer" -C "$work/root" --no-same-owner
if [ "$(cat "$work/root/etc/rivet-computer-version")" != "$version" ]; then
    say "The image tagged $version holds another version of the Rivet apps, so nothing was installed."
    exit 1
fi

for program in $programs; do
    install -m 755 "$work/root/usr/local/bin/$program" /usr/local/bin/
done
mkdir -p /usr/local/share /usr/local/lib /home/rivet /run/rivet-computer
# The rest of the image's programs: what tells the Rivet why apt-get and sudo aren't for it.
cp -R "$work/root/usr/local/bin/." /usr/local/bin/
cp -R "$work/root/usr/local/share/." /usr/local/share/
cp -R "$work/root/usr/local/lib/." /usr/local/lib/
# rivet-desktop's default apps and Rivet's wallpapers, where a desktop has them too.
if [ -d "$work/root/usr/share" ]; then cp -R "$work/root/usr/share/." /usr/share/; fi
# Settings: the browser's policies, the path to what the Rivet installs in its home folder, the
# screen session's folder, which is made again each time the machine starts, and the terminal
# rivet-desktop makes the default.
for dir in chromium profile.d tmpfiles.d xdg; do
    if [ -d "$work/root/etc/$dir" ]; then
        mkdir -p "/etc/$dir"
        cp -R "$work/root/etc/$dir/." "/etc/$dir/"
    fi
done
chown rivet: /run/rivet-computer
chmod 700 /run/rivet-computer
# A home folder kept from when programs here ran as root is handed to the user: only what isn't
# the user's yet, and the folder itself last, so a run that stopped partway picks up from there.
if [ "$(stat -c %U /home/rivet)" != rivet ]; then
    find /home/rivet -xdev -mindepth 1 ! -user rivet -exec chown -h rivet: {} +
    chown rivet: /home/rivet
fi
ldconfig
# Which release each Rivet program was built from.
[ ! -f "$work/root/etc/rivet-computer-releases" ] || cp "$work/root/etc/rivet-computer-releases" /etc/
# Written last, so a run that stops partway is run again in full.
cp "$work/root/etc/rivet-computer-version" /etc/rivet-computer-version
say "This machine is a Rivet computer at version $version."
