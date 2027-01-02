#!/bin/sh
# Regenerate the README pictures of Rivet Snip, Vice, Calendar, Color, Long Shot, Fetch, Reader, Mail,
# Bookmarks, Recap, Calc, Gauge, Disk Jockey, Terminal, Contacts and Manager (docs/screenshots/rivet-APP-wide.png, and
# welcome-*.png for Manager) in the Rivet scheme, in a throwaway home with each app's sample data, so
# they never show anyone's real files, events or desktop colors.
set -e
cd "$(dirname "$0")/../.."
cargo build -q -p rivet-snip -p rivet-vice -p rivet-calendar -p rivet-color -p rivet-longshot -p rivet-fetch -p rivet-terminal -p rivet-reader -p rivet-mail -p rivet-bookmarks -p rivet-recap -p rivet-contacts -p rivet-calc -p rivet-gauge -p rivet-diskjockey -p rivet-manager -p rivet-build
# Rivet Reader draws PDFs with PDFium, kept beside the program in target/lib.
[ -f target/lib/rivet-reader/libpdfium.so ] || sh utilities/lib/pdfium.sh target/lib/rivet-reader
OUT="$(pwd)/docs/screenshots"
BIN="$(pwd)/target/debug"
mkdir -p "$OUT"
T="$(mktemp -d /tmp/rivet-app-docs-XXXXXX)"
mkdir -p "$T/home"
# The Rivet scheme as the chosen palette (what Rivet Shell's settings write), so every app
# draws in the website's pink; shot() picks its light version for a light picture.
. utilities/lib/shot-palette.sh
shot_palette "$T/config"
export HOME="$T/home" TMPDIR="$T" XDG_CONFIG_HOME="$T/config" XDG_DATA_HOME="$T/data" XDG_CACHE_HOME="$T/cache"
export RIVET_SHOT_SIZE=1280x800

"$BIN/rivet-snip" --screenshot "$OUT/rivet-snip-wide.png"
# Recording: what to record, and trimming the finished video, side by side.
env -u RIVET_SHOT_SIZE RIVET_SHOT_SCALE=2 "$BIN/rivet-snip" record --screenshot "$T/snip-record.png"
env -u RIVET_SHOT_SIZE RIVET_SNIP_RECORD=trim RIVET_SHOT_SCALE=2 "$BIN/rivet-snip" video --screenshot "$T/snip-trim.png"
python3 -I -c 'import sys
from PIL import Image, ImageDraw, ImageFilter
a, b = (Image.open(f).convert("RGB") for f in sys.argv[1:3])
bg = a.getpixel((2, 2))
gap = 120
w, h = a.width + gap + b.width, max(a.height, b.height)
out = Image.new("RGB", (2560, 1600), tuple(c * 3 // 5 for c in bg))
x, y = (2560 - w) // 2, (1600 - h) // 2
spots = [(a, (x, y + (h - a.height) // 2)), (b, (x + a.width + gap, y + (h - b.height) // 2))]
shade = Image.new("L", out.size, 0)
for im, (px, py) in spots:
    ImageDraw.Draw(shade).rounded_rectangle((px - 4, py + 16, px + im.width + 4, py + im.height + 28), 28, fill=150)
out.paste((0, 0, 0), (0, 0), shade.filter(ImageFilter.GaussianBlur(28)))
for im, (px, py) in spots:
    mask = Image.new("L", im.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, im.width - 1, im.height - 1), 20, fill=255)
    out.paste(im, (px, py), mask)
    ImageDraw.Draw(out).rounded_rectangle((px, py, px + im.width - 1, py + im.height - 1), 20, outline=tuple(min(255, c + 40) for c in bg), width=2)
out.resize((1280, 800), Image.LANCZOS).save(sys.argv[3], optimize=True)' "$T/snip-record.png" "$T/snip-trim.png" "$OUT/rivet-snip-record-wide.png"
"$BIN/rivet-vice" --screenshot "$OUT/rivet-vice-wide.png"
RIVET_CALENDAR_VIEW=month "$BIN/rivet-calendar" --screenshot "$OUT/rivet-calendar-wide.png"
RIVET_CALENDAR_VIEW=month RIVET_CALENDAR_DETAILS=meet RIVET_CALENDAR_ME=riley@example.org "$BIN/rivet-calendar" --screenshot "$OUT/rivet-calendar-invite-wide.png"
"$BIN/rivet-color" --screenshot "$OUT/rivet-color-wide.png"
# Rivet Color's loupe in each style, two by two: Modern, Retro, then Glass, Aged Beige.
for s in modern retro glass beige; do RIVET_STYLE=$s RIVET_COLOR_SCENE=loupe RIVET_COLOR_SCALE=2 "$BIN/rivet-color" --screenshot "$T/loupe-$s.png"; done
python3 -I -c 'import sys
from PIL import Image
t = sys.argv[1]
ims = [Image.open(f"{t}/loupe-{s}.png").convert("RGB") for s in ("modern", "retro", "glass", "beige")]
w, h = ims[0].size
out = Image.new("RGB", (w * 2, h * 2))
for i, im in enumerate(ims):
    out.paste(im, ((i % 2) * w, (i // 2) * h))
out.resize((1280, 800), Image.LANCZOS).save(sys.argv[2], optimize=True)' "$T" "$OUT/rivet-color-loupes-wide.png"
"$BIN/rivet-mail" --screenshot "$OUT/rivet-mail-wide.png"
"$BIN/rivet-bookmarks" --screenshot "$OUT/rivet-bookmarks-wide.png"
"$BIN/rivet-calc" --screenshot "$OUT/rivet-calc-wide.png"
"$BIN/rivet-gauge" --screenshot "$OUT/rivet-gauge-wide.png"
"$BIN/rivet-diskjockey" --screenshot "$OUT/rivet-diskjockey-wide.png"
RIVET_RECAP_SCENE=recording "$BIN/rivet-recap" --screenshot "$OUT/rivet-recap-wide.png"
# Rivet Long Shot makes its own sample pictures (in the throwaway home's Pictures) when given none.
RIVET_LONGSHOT_DETAILS=1 RIVET_LONGSHOT_PICK=0 "$BIN/rivet-longshot" --screenshot "$OUT/rivet-longshot-wide.png"
RIVET_LONGSHOT_PICK=1 RIVET_LONGSHOT_ZOOM=100 "$BIN/rivet-longshot" --screenshot "$OUT/rivet-longshot-zoom-wide.png"
RIVET_LONGSHOT_PICK=0 RIVET_LONGSHOT_TURN=1 "$BIN/rivet-longshot" --screenshot "$OUT/rivet-longshot-turn-wide.png"

# Rivet Reader with the sample field guide and comic (utilities/lib/reader-samples.py).
python3 utilities/lib/reader-samples.py "$T/docs" >/dev/null
GUIDE="$T/docs/Rivet Field Guide.pdf"
RIVET_READER_FILE="$GUIDE" RIVET_READER_PAGE=3 RIVET_READER_SIDEBAR=pages RIVET_READER_DARK=off "$BIN/rivet-reader" --screenshot "$OUT/rivet-reader-wide.png"
RIVET_READER_FILE="$GUIDE" RIVET_READER_PAGE=3 RIVET_READER_SIDEBAR=outline RIVET_READER_DARK=off RIVET_READER_FIND=panel "$BIN/rivet-reader" --screenshot "$OUT/rivet-reader-find-wide.png"
RIVET_READER_FILE="$GUIDE" RIVET_READER_PAGE=8 RIVET_READER_SIDEBAR=pages RIVET_READER_DARK=on "$BIN/rivet-reader" --screenshot "$OUT/rivet-reader-dark-wide.png"
RIVET_READER_FILE="$T/docs/Rivet at the Market.cbz" RIVET_READER_PAGE=4 RIVET_READER_VIEW=single RIVET_READER_SIDEBAR=pages "$BIN/rivet-reader" --screenshot "$OUT/rivet-reader-comic-wide.png"

# rivetfetch in Rivet Terminal, with RIVET_FETCH_DEMO's made-up computer instead of this one.
cat > "$T/fetch.sh" <<'EOF'
#!/bin/bash
e=$(printf '\033')
p() { printf '%s[1;32mrivet%s[0m@%s[1;34mdemo%s[0m %s[36m~%s[0m %s[1;35m>%s[0m %s' "$e" "$e" "$e" "$e" "$e" "$e" "$e" "$e" "$1"; }
p 'rivetfetch'; echo
rivetfetch --color always --modules title,separator,os,host,kernel,uptime,packages,shell,wm,terminal,cpu,gpu,memory,disk,rivet,break,colors
p ''
exec sleep 600
EOF
shot_palette "$T/config"
PATH="$BIN:$PATH" RIVET_FETCH_DEMO=1 RIVET_SHOT_AFTER=200 "$BIN/rivet-terminal" --screenshot "$OUT/rivet-fetch-wide.png" -e bash "$T/fetch.sh"
# The rivet-build command in Rivet Terminal, listing this repository's apps under a made-up prompt.
cat > "$T/cli.sh" <<'EOF'
#!/bin/bash
e=$(printf '\033')
p() { printf '%s[1;32mrivet%s[0m@%s[1;34mdemo%s[0m %s[36m~/apps%s[0m %s[1;35m>%s[0m %s' "$e" "$e" "$e" "$e" "$e" "$e" "$e" "$e" "$1"; }
cd "$REPO"
printf '\033]0;apps\007'
p 'rivet-build --version'; echo
rivet-build --version
p 'rivet-build manifest'; echo
rivet-build manifest
p ''
exec sleep 600
EOF
PATH="$BIN:$PATH" REPO="$(pwd)" RIVET_SHOT_SIZE=1280x800 RIVET_SHOT_AFTER=300 "$BIN/rivet-terminal" --screenshot "$OUT/rivet-build-wide.png" -e bash "$T/cli.sh"
# Rivet Terminal showing a picture with kitty's graphics protocol, as kitten icat does, under a
# made-up prompt. The picture is utilities/lib/terminal-picture.svg.
rsvg-convert utilities/lib/terminal-picture.svg -o "$T/hills.png"
cat > "$T/kitty.sh" <<'EOF'
#!/bin/bash
# Waits for the window to give the terminal its size, which the picture is fitted to.
sleep 0.5
e=$(printf '\033')
p() { printf '%s[1;32mrivet%s[0m@%s[1;34mdemo%s[0m %s[36m~/Pictures%s[0m %s[1;35m>%s[0m %s' "$e" "$e" "$e" "$e" "$e" "$e" "$e" "$e" "$1"; }
icat() {
    data=$(base64 -w0 "$1")
    first=1
    while [ -n "$data" ]; do
        chunk=${data:0:4096}; data=${data:4096}
        more=0; [ -n "$data" ] && more=1
        if [ $first = 1 ]; then printf '\033_Ga=T,f=100,c=%s,m=%s;%s\033\\' "$2" "$more" "$chunk"; first=0
        else printf '\033_Gm=%s;%s\033\\' "$more" "$chunk"; fi
    done
    echo
}
printf '\033]0;Pictures\007'
p 'ls'; echo
printf 'harbor-at-dusk.png  hills.png  beach.jpg\n'
p 'kitten icat hills.png'; echo
icat "$PIC" 64
p ''
exec sleep 600
EOF
PIC="$T/hills.png" RIVET_SHOT_SIZE=1280x800 RIVET_SHOT_AFTER=400 "$BIN/rivet-terminal" --screenshot "$OUT/rivet-terminal-images-wide.png" -e bash "$T/kitty.sh"
# Rivet Terminal with three panes of its own demo session (a sample project, a made-up prompt).
RIVET_TERM_SPLIT=3 "$BIN/rivet-terminal" --screenshot "$OUT/rivet-terminal-wide.png"

# Rivet Contacts, light, with its sample address books and one person open.
shot_palette "$T/config" RIVET_CONTACTS_THEME=light
RIVET_CONTACTS_THEME=light RIVET_CONTACTS_SELECT=1 "$BIN/rivet-contacts" --screenshot "$OUT/rivet-contacts-wide-light.png"

# Rivet Manager with its demo releases (two updates ready), its Doctor and its Settings.
shot_palette "$T/config"
"$BIN/rivet-manager" --screenshot "$OUT/welcome-wide.png"
RIVET_MANAGER_VIEW=doctor "$BIN/rivet-manager" --screenshot "$OUT/welcome-doctor-wide.png"
RIVET_MANAGER_VIEW=settings RIVET_MANAGER_SETTINGS=updates "$BIN/rivet-manager" --screenshot "$OUT/welcome-settings-wide.png"
rm -rf "$T"
echo "Saved rivet-{snip,snip-record,vice,calendar,calendar-invite,color,longshot,longshot-zoom,longshot-turn,fetch,reader,reader-find,reader-dark,reader-comic,mail,bookmarks,recap,calc,gauge,diskjockey,terminal,contacts}-wide.png and welcome-*-wide.png in $OUT"
