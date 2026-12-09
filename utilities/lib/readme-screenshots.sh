#!/bin/sh
# Regenerate the pictures at the top of the repository's README: the desktop (Rivet Shell over
# the dusk wallpaper, in the colors matugen makes from it) and a few apps in the Rivet scheme, each
# in Retro and in Modern. Everything runs in a throwaway home with sample data and the sample
# person Rivet, so nothing of yours is read or shown. Needs matugen and ImageMagick.
set -e
cd "$(dirname "$0")/../.."
command -v matugen >/dev/null || { echo "readme-screenshots: matugen is needed for the desktop's colors" >&2; exit 1; }
command -v magick >/dev/null || { echo "readme-screenshots: ImageMagick (magick) is needed" >&2; exit 1; }
cargo build -q -p rivet-shell -p rivet-files -p rivet-notes -p rivet-edit -p rivet-calendar
python3 docs/mascot/wallpaper.py --bare
WALL="$(pwd)/docs/mascot/wallpaper/dusk.png"
OUT="$(pwd)/docs/screenshots"
BIN="$(pwd)/target/debug"
T="$(mktemp -d /tmp/rivet-readme-XXXXXX)"
trap 'rm -rf "$T"' EXIT

# The desktop, at two pixels to a point, in both styles.
mkdir -p "$T/desk/matugen/templates" "$T/desk/rivet"
XDG_CONFIG_HOME="$T/desk" "$BIN/rivet-shell" matugen-template > "$T/desk/matugen/templates/rivet-colors.css"
cat > "$T/desk/matugen/config.toml" <<CONF
[config]

[templates.rivet]
input_path = '$T/desk/matugen/templates/rivet-colors.css'
output_path = '$T/desk/rivet/colors.css'
CONF
matugen image "$WALL" -m dark -c "$T/desk/matugen/config.toml" -q
# The apps' launcher entries and icons, and nothing else, so the dock and the launcher show the
# Rivet apps installed and no other program on this computer.
mkdir -p "$T/share/applications" "$T/share/icons/hicolor/scalable/apps"
for a in files notes edit terminal ftp snip vice calendar color manager; do cp "apps/rivet-$a/data/rivet-$a.desktop" "$T/share/applications/"; done
cp apps/rivet-shell/data/rivet-shell-settings.desktop "$T/share/applications/"
cp apps/*/data/*.svg "$T/share/icons/hicolor/scalable/apps/"
printf '[Icon Theme]\nName=Hicolor\nDirectories=scalable/apps\n\n[scalable/apps]\nSize=64\nMinSize=8\nMaxSize=512\nType=Scalable\n' > "$T/share/icons/hicolor/index.theme"
desktop() {
    style=$1; shift
    env XDG_CONFIG_HOME="$T/desk" XDG_DATA_HOME="$T/share" XDG_DATA_DIRS="$T/share" RIVET_STYLE=$style RIVET_SHELL_WALL="$WALL" RIVET_SHOT_SIZE=1440x810 RIVET_SHOT_SCALE=2 "$@" \
        "$BIN/rivet-shell" --screenshot "$T/desktop-$style.png"
    magick "$T/desktop-$style.png" -quality 88 "$OUT/readme-desktop-$style.jpg"
}
# Retro with the launcher open, Modern with quick settings.
desktop retro RIVET_SHELL_POPUP=launcher
desktop modern RIVET_SHELL_POPUP=control

# The apps, in the Rivet scheme (as app-screenshots.sh draws them), in a home that is Rivet's.
H="$T/rivet"
for d in Desktop Documents Downloads Music Pictures Projects Videos; do mkdir -p "$H/$d"; done
for f in notes.txt todo.md; do : > "$H/$f"; done
for f in field-guide.pdf budget.ods slides.odp letter.odt; do : > "$H/Documents/$f"; done
for f in dusk.png; do cp "$WALL" "$H/Pictures/$f"; done
for f in harbor-lights.mp3; do : > "$H/Music/$f"; done
for f in main.rs Cargo.toml README.md; do : > "$H/Projects/$f"; done
mkdir -p "$T/config/rivet"
cat > "$T/config/rivet/palette.css" <<'EOF'
/* Rivet colors: Rivet */
@define-color accent_bg_color #d53f8c;
@define-color accent_fg_color #ffffff;
@define-color window_bg_color #281d24;
@define-color window_fg_color #e8dde3;
@define-color headerbar_bg_color #281d24;
@define-color sidebar_bg_color #241920;
@define-color view_bg_color #1e131a;
@define-color view_fg_color #e8dde3;
@define-color popover_bg_color #32272e;
@define-color secondary #0084b8;
@define-color tertiary #fff270;
EOF
export HOME="$H" TMPDIR="$T" XDG_CONFIG_HOME="$T/config" XDG_DATA_HOME="$T/data" XDG_CACHE_HOME="$T/cache"
export RIVET_SHOT_SIZE=1280x800
for style in retro modern; do
    RIVET_STYLE=$style RIVET_ICONS=builtin "$BIN/rivet" "$H" --screenshot "$OUT/readme-files-$style.png"
    RIVET_STYLE=$style RIVET_NOTES_LIVE=1 RIVET_NOTES_OPEN=Welcome.md "$BIN/rivet-notes" --screenshot "$OUT/readme-notes-$style.png"
    RIVET_STYLE=$style RIVET_EDIT_THEME=dark RIVET_EDIT_OPEN=web/app.js,Cargo.toml,src/main.rs RIVET_EDIT_LINE=9 \
        "$BIN/rivet-edit" --screenshot "$OUT/readme-edit-$style.png"
    RIVET_STYLE=$style RIVET_CALENDAR_VIEW=month "$BIN/rivet-calendar" --screenshot "$OUT/readme-calendar-$style.png"
done
echo "Saved readme-desktop-{retro,modern}.jpg and readme-{files,notes,edit,calendar}-{retro,modern}.png in $OUT"
