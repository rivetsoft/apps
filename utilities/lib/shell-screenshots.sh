#!/bin/sh
# Regenerate Rivet Shell's README pictures: the demo desktop over a wallpaper
# (docs/screenshots/shell-wide.jpg, and shell-beige.jpg in Aged Beige), in the colors matugen makes
# from that wallpaper, at two pixels to a point, with the power dialog, the Start Menu and the
# on-screen keyboard open on it, then five Settings pages in the Rivet scheme, and Rivet Lockbox's unlock prompt and Passwords page.
#
#   utilities/rivet-dev shell-screenshots WALLPAPER
#
# The README's wallpaper is the dusk without Rivet, who stays out of pictures of the desktop:
# `python3 docs/mascot/wallpaper.py --bare` writes it to docs/mascot/wallpaper/dusk.png (the PNG
# isn't kept in the repository; its SVG is).
# Nothing of yours is read or changed: the colors are made in a throwaway folder.
set -e
WALL=$(realpath "${1:?usage: rivet-dev shell-screenshots WALLPAPER}")
cd "$(dirname "$0")/../.."
command -v matugen >/dev/null || { echo "shell-screenshots: matugen is needed for the colors" >&2; exit 1; }
cargo build -q -p rivet-shell
OUT="docs/screenshots"
T="$(mktemp -d /tmp/rivet-shell-docs-XXXXXX)"
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/matugen/templates" "$T/rivet"

# Rivet's colors from the picture, as the shell has matugen make them.
XDG_CONFIG_HOME="$T" target/debug/rivet-shell matugen-template > "$T/matugen/templates/rivet-colors.css"
cat > "$T/matugen/config.toml" <<CONF
[config]

[templates.rivet]
input_path = '$T/matugen/templates/rivet-colors.css'
output_path = '$T/rivet/colors.css'
CONF
# matugen 4 asks which color when a picture has several; --source-color-index picks the first.
matugen image "$WALL" -m dark -c "$T/matugen/config.toml" -q --source-color-index 0 2>/dev/null || matugen image "$WALL" -m dark -c "$T/matugen/config.toml" -q

# The apps' launcher entries and icons, so the dock shows the Rivet apps it pins whether or not
# they're installed here. The system's folders stay after them, for gsettings and its fonts.
mkdir -p "$T/share/applications" "$T/share/icons/hicolor/scalable/apps"
for a in files notes edit terminal ftp snip vice calendar color manager; do cp "apps/rivet-$a/data/rivet-$a.desktop" "$T/share/applications/"; done
cp apps/rivet-shell/data/rivet-shell-settings.desktop "$T/share/applications/"
cp apps/*/data/*.svg "$T/share/icons/hicolor/scalable/apps/"
printf '[Icon Theme]\nName=Hicolor\nDirectories=scalable/apps\n\n[scalable/apps]\nSize=64\nMinSize=8\nMaxSize=512\nType=Scalable\n' > "$T/share/icons/hicolor/index.theme"
export XDG_DATA_DIRS="$T/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"

XDG_CONFIG_HOME="$T" RIVET_SHELL_WALL="$WALL" RIVET_SHOT_SIZE=1440x810 RIVET_SHOT_SCALE=2 \
    target/debug/rivet-shell --screenshot "$T/shell-wide.png"
# A photograph: far smaller as a JPEG than as a PNG.
if command -v magick >/dev/null; then
    magick "$T/shell-wide.png" -quality 90 "$OUT/shell-wide.jpg"
else
    python3 -c "import sys; from PIL import Image; Image.open(sys.argv[1]).convert('RGB').save(sys.argv[2], quality=90, optimize=True)" "$T/shell-wide.png" "$OUT/shell-wide.jpg"
fi
echo "Wrote $OUT/shell-wide.jpg"
# The same desktop in Aged Beige, light.
XDG_CONFIG_HOME="$T" RIVET_STYLE=beige RIVET_SHELL_THEME=light RIVET_SHELL_WALL="$WALL" RIVET_SHOT_SIZE=1440x810 RIVET_SHOT_SCALE=2 \
    target/debug/rivet-shell --screenshot "$T/shell-beige.png"
if command -v magick >/dev/null; then
    magick "$T/shell-beige.png" -quality 90 "$OUT/shell-beige.jpg"
else
    python3 -c "import sys; from PIL import Image; Image.open(sys.argv[1]).convert('RGB').save(sys.argv[2], quality=90, optimize=True)" "$T/shell-beige.png" "$OUT/shell-beige.jpg"
fi
echo "Wrote $OUT/shell-beige.jpg"
# What's new in 0.14.0 on the same desktop: the power dialog, the Start Menu and the on-screen keyboard.
desk() {
    out=$1; shift
    env XDG_CONFIG_HOME="$T" RIVET_SHELL_WALL="$WALL" RIVET_SHOT_SIZE=1440x810 RIVET_SHOT_SCALE=2 "$@" target/debug/rivet-shell --screenshot "$T/$out.png"
    if command -v magick >/dev/null; then
        magick "$T/$out.png" -quality 90 "$OUT/$out.jpg"
    else
        python3 -c "import sys; from PIL import Image; Image.open(sys.argv[1]).convert('RGB').save(sys.argv[2], quality=90, optimize=True)" "$T/$out.png" "$OUT/$out.jpg"
    fi
    echo "Wrote $OUT/$out.jpg"
}
desk shell-power-dialog RIVET_SHELL_POPUP=power RIVET_SHELL_POWER=dialog
desk shell-start-menu RIVET_SHELL_POPUP=start-menu
desk shell-osk RIVET_SHELL_OSK=1
# Rivet Lockbox's README: the shell's unlock prompt for the keyring, on the same desktop.
desk rivet-lockbox-unlock RIVET_SHELL_POPUP=keyring

# Settings pages in the Rivet scheme, as the README shows them: the Desktop page, Dynamic icons,
# Title bars (with Appearance's sections in the sidebar), Accessibility and Network.
. utilities/lib/shot-palette.sh
mkdir -p "$T/settings/home"
shot_palette "$T/settings/config"
settings() { out=$1; shift; env HOME="$T/settings/home" XDG_CONFIG_HOME="$T/settings/config" XDG_DATA_HOME="$T/settings/data" XDG_CACHE_HOME="$T/settings/cache" "$@" target/debug/rivet-shell settings --screenshot "$OUT/$out"; }
settings shell-desktop-page.png RIVET_SHELL_PAGE=Desktop
settings shell-dynamic-icons.png RIVET_SHELL_PAGE=Appearance/Icons RIVET_SHELL_SHOW=dynamic-icons RIVET_SHELL_DYNAMIC_ICONS=1
settings shell-title-bars.png "RIVET_SHELL_PAGE=Appearance/Title bars"
settings shell-accessibility.png RIVET_SHELL_PAGE=Accessibility
settings shell-network.png RIVET_SHELL_PAGE=Network
# Rivet Lockbox's README: the Passwords page with its made-up passwords.
settings rivet-lockbox-passwords.png RIVET_SHELL_PAGE=Passwords
echo "Wrote the Settings pictures in $OUT"
