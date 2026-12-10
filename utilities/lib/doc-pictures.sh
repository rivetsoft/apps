#!/bin/sh
# rivet-dev doc-pictures [--only NAME]: the pictures of the shared parts, drawn by the crates
# themselves (utilities/gallery): the anatomy of an app window (docs/screenshots/app-anatomy*.png,
# in docs/ecosystem.md) and the component gallery (docs/screenshots/components/, in
# docs/components.md). Light and dark in the Rivet scheme; the anatomy window and the glyph sheet
# in Retro too. --only NAME draws one picture (a component, or app-anatomy, app-anatomy-prefs,
# app-anatomy-states) in every theme.
set -e
cd "$(dirname "$0")/../.."
. utilities/lib/shot-palette.sh
cargo build -q -p rivet-gallery
OUT="$(pwd)/docs/screenshots"
BIN="$(pwd)/target/debug/rivet-gallery"
T="$(mktemp -d /tmp/rivet-doc-pictures-XXXXXX)"
mkdir -p "$T/home"
touch "$T/start"
for theme in dark light; do
    shot_palette "$T/config-$theme" "RIVET_THEME=$theme"
    for style in modern retro; do
        retro=""
        [ "$style" = retro ] && retro=--retro
        env HOME="$T/home" TMPDIR="$T" XDG_CONFIG_HOME="$T/config-$theme" XDG_DATA_HOME="$T/data" XDG_CACHE_HOME="$T/cache" RIVET_SHOT_SCALE=2 \
            "$BIN" "$OUT" --theme "$theme" $retro "$@"
    done
done
# Down to 256 colors, as the pictures are flat: a quarter of the size, the same to the eye.
if command -v magick >/dev/null; then
    find "$OUT" -name '*.png' -newer "$T/start" -print0 | xargs -0 -P 2 -I{} magick {} -strip -dither None -colors 256 PNG8:{}
else
    echo "doc-pictures: no ImageMagick (magick), so the pictures are left at full size" >&2
fi
rm -rf "$T"
