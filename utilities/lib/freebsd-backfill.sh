#!/bin/sh
# Which published releases still lack their FreeBSD download, for the Release workflow to build it
# from the release's tag and add it (docs/releasing.md, FreeBSD).
#
#   gh api --paginate repos/OWNER/NAME/releases | sh utilities/lib/freebsd-backfill.sh latest
#       each app's newest published release, when it has no FreeBSD download yet
#   ... | sh utilities/lib/freebsd-backfill.sh rivet-notes-v0.8.0 v0.14.1
#       those releases (published ones only)
#
# Prints one "APP TAG" line for each. Apps that get no FreeBSD download (NO_FREEBSD=1 in apps.sh)
# and held ones are left out.
set -eu
cd "$(dirname "$0")/../.."
. ./utilities/lib/apps.sh
[ $# -gt 0 ] || { echo "Which releases? latest, or their tags" >&2; exit 2; }
releases=$(mktemp)
trap 'rm -f "$releases"' EXIT
# One line per published release: TAG ASSET... (gh api --paginate prints one JSON array a page).
python3 -c '
import json, sys
text = sys.stdin.read()
dec, i, out = json.JSONDecoder(), 0, []
while i < len(text):
    if text[i].isspace():
        i += 1
        continue
    page, i = dec.raw_decode(text, i)
    out += page
for r in out:
    if not r.get("draft") and r.get("published_at"):
        print(r["tag_name"], *[a["name"] for a in r.get("assets", [])])
' > "$releases"

# The FreeBSD download's name for the selected app's tag.
archive() { echo "$DIST_NAME-${1#"$TAG_PREFIX"}-x86_64-freebsd.tar.gz"; }
has() { grep "^$1 " "$releases" | tr ' ' '\n' | grep -qxF "$2"; }
wanted() { [ -z "$HOLD" ] && [ -z "$NO_FREEBSD" ]; }
# Softcore builds on FreeBSD from after 0.8.0: its tags up to there have no FreeBSD download to make.
too_old() { [ "$APP_ID" = softcore ] && printf '%s\n%s\n' "${1#"$TAG_PREFIX"}" 0.8.0 | sort -C -V; }

if [ "$1" = latest ]; then
    for a in $ALL_APPS; do
        app_select "$a"
        wanted || continue
        # The newest version among this app's tags (PREFIX + a version, so no edge tags).
        tag=$(cut -d' ' -f1 "$releases" | while read -r t; do
            v=${t#"$TAG_PREFIX"}
            [ "$v" != "$t" ] || continue
            case "$v" in [0-9]*.[0-9]*.[0-9]*) ;; *) continue ;; esac
            # Rivet Files' "v" would take another app's tag ("v" + "0.1.0" only).
            case "$v" in *[!0-9.]*) continue ;; esac
            echo "$v $t"
        done | sort -V | tail -n 1 | cut -d' ' -f2)
        [ -n "$tag" ] || continue
        too_old "$tag" && continue
        has "$tag" "$(archive "$tag")" || echo "$APP_ID $tag"
    done
    exit 0
fi
for tag in "$@"; do
    app=$(app_of_tag "$tag")
    [ -n "$app" ] || { echo "$tag isn't any app's release tag" >&2; exit 1; }
    grep -q "^$tag\( \|$\)" "$releases" || { echo "$tag isn't a published release" >&2; exit 1; }
    app_select "$app"
    wanted || { echo "$TITLE gets no FreeBSD download" >&2; exit 1; }
    ! too_old "$tag" || { echo "$tag is from before $TITLE built on FreeBSD" >&2; exit 1; }
    echo "$APP_ID $tag"
done
