#!/bin/sh
# Regenerate the README pictures of Rivet Snip, Vice, Calendar, Color, Long Shot, Fetch, Reader, Mail,
# Bookmarks, Recap, Terminal, Contacts and Manager (docs/screenshots/rivet-APP-wide.png, and
# welcome-*.png for Manager) in the Rivet scheme, in a throwaway home with each app's sample data, so
# they never show anyone's real files, events or desktop colors.
set -e
cd "$(dirname "$0")/../.."
cargo build -q -p rivet-snip -p rivet-vice -p rivet-calendar -p rivet-color -p rivet-longshot -p rivet-fetch -p rivet-terminal -p rivet-reader -p rivet-mail -p rivet-bookmarks -p rivet-recap -p rivet-contacts -p rivet-manager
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
"$BIN/rivet-vice" --screenshot "$OUT/rivet-vice-wide.png"
RIVET_CALENDAR_VIEW=month "$BIN/rivet-calendar" --screenshot "$OUT/rivet-calendar-wide.png"
"$BIN/rivet-color" --screenshot "$OUT/rivet-color-wide.png"
"$BIN/rivet-mail" --screenshot "$OUT/rivet-mail-wide.png"
"$BIN/rivet-bookmarks" --screenshot "$OUT/rivet-bookmarks-wide.png"
RIVET_RECAP_SCENE=recording "$BIN/rivet-recap" --screenshot "$OUT/rivet-recap-wide.png"
# Rivet Long Shot makes its own sample pictures (in the throwaway home's Pictures) when given none.
RIVET_LONGSHOT_DETAILS=1 RIVET_LONGSHOT_PICK=0 "$BIN/rivet-longshot" --screenshot "$OUT/rivet-longshot-wide.png"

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
# Rivet Terminal with three panes, each a shell with a made-up prompt in a sample project.
P="$T/home/Projects/harbor"
mkdir -p "$P/src" "$T/panes"
printf '[package]\nname = "harbor"\nversion = "0.3.0"\nedition = "2024"\n' > "$P/Cargo.toml"
printf '# Harbor\n\nTide tables for the harbor, in the terminal.\n' > "$P/README.md"
cat > "$P/src/main.rs" <<'EOF'
use std::env;

/// The tide at a harbor, in meters above the chart's datum.
struct Tide {
    hour: u32,
    height: f32,
}

fn main() {
    let harbor = env::args().nth(1).unwrap_or_else(|| "Portland".into());
    let tides = [Tide { hour: 4, height: 0.3 }, Tide { hour: 10, height: 2.9 }, Tide { hour: 16, height: 0.4 }];
    println!("Tides at {harbor}:");
    for t in &tides {
        println!("  {:02}:00  {:.1} m", t.hour, t.height);
    }
}
EOF
printf 'pub fn knots(meters_per_second: f32) -> f32 {\n    meters_per_second * 1.943_844\n}\n' > "$P/src/speed.rs"
touch -d '2026-12-01 09:30' "$P/Cargo.toml" "$P/README.md" "$P/src" "$P/src/main.rs" "$P/src/speed.rs"
cat > "$T/rc" <<'EOF'
PS1='\[\e[1;32m\]rivet\[\e[0m\]@\[\e[1;34m\]demo\[\e[0m\] \[\e[36m\]\W\[\e[0m\] \[\e[1;35m\]>\[\e[0m\] '
cd ~/Projects/harbor
p() { printf '\033[1;32mrivet\033[0m@\033[1;34mdemo\033[0m \033[36mharbor\033[0m \033[1;35m>\033[0m %s\n' "$1"; }
for n in 0 1 2; do mkdir "$PANES/$n" 2>/dev/null && break; done
case $n in
0) p 'ls -go --color=always src'; ls -go --time-style=+'%b %e %H:%M' --color=always src ;;
1) p 'cat src/main.rs'; cat src/main.rs ;;
2) p 'wc -l Cargo.toml README.md src/*.rs'; wc -l Cargo.toml README.md src/*.rs ;;
esac
EOF
printf '#!/bin/sh\nexec bash --rcfile "%s" -i\n' "$T/rc" > "$T/demo-shell"
chmod +x "$T/demo-shell"
PANES="$T/panes" SHELL="$T/demo-shell" RIVET_TERM_SPLIT=3 RIVET_SHOT_AFTER=200 "$BIN/rivet-terminal" --screenshot "$OUT/rivet-terminal-wide.png"

# Rivet Contacts, light, with its sample address books and one person open.
shot_palette "$T/config" RIVET_CONTACTS_THEME=light
RIVET_CONTACTS_THEME=light RIVET_CONTACTS_SELECT=1 "$BIN/rivet-contacts" --screenshot "$OUT/rivet-contacts-wide-light.png"

# Rivet Manager with its demo releases (two updates ready), its Doctor and its Settings.
shot_palette "$T/config"
"$BIN/rivet-manager" --screenshot "$OUT/welcome-wide.png"
RIVET_MANAGER_VIEW=doctor "$BIN/rivet-manager" --screenshot "$OUT/welcome-doctor-wide.png"
RIVET_MANAGER_VIEW=settings RIVET_MANAGER_SETTINGS=updates "$BIN/rivet-manager" --screenshot "$OUT/welcome-settings-wide.png"
rm -rf "$T"
echo "Saved rivet-{snip,vice,calendar,color,longshot,fetch,reader,reader-find,reader-dark,reader-comic,mail,bookmarks,recap,terminal,contacts}-wide.png and welcome-*-wide.png in $OUT"
