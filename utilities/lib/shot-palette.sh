# Sourced by the screenshot scripts, from the repository's top folder.
# shot_palette CONFIG [VAR=VALUE…]: make the Rivet scheme (the website's pink) the chosen palette
# in CONFIG, an XDG_CONFIG_HOME. A chosen palette sets light or dark itself, so when a pair asks for
# light (RIVET_THEME=light, RIVET_EDIT_THEME=light and the like) it is the light version.
# shot_palette CONFIG none: no chosen palette, for pictures of the desktop's own colors.
SHOT_PALETTES="$(pwd)/utilities/lib"
shot_palette() {
    cfg=$1
    shift
    mkdir -p "$cfg/rivet"
    if [ "$1" = none ]; then
        rm -f "$cfg/rivet/palette.css"
        return
    fi
    f="$SHOT_PALETTES/rivet-palette.css"
    for a in "$@"; do
        case "$a" in RIVET_*THEME=light) f="$SHOT_PALETTES/rivet-palette-light.css" ;; esac
    done
    cp "$f" "$cfg/rivet/palette.css"
}
