#!/bin/sh
# Changelog fragments: what the next release of an app will say.
#
#   utilities/rivet-dev changes [APP]     print the next release's notes
#
# A change a person would notice adds a file of its own, apps/<app>/changes/<short-name>.md, with
# one or more bullets, instead of editing CHANGELOG.md, so two pull requests never touch the same
# file. bump (and edge) turn them into the version's section, after anything already under
# "## Unreleased", and delete them in the same commit. bump.sh and edge.sh source this file for
# the functions below; each takes the app's folder (apps/rivet-notes).

# The app's fragments, oldest first: by the date of the commit that added each, then by name.
# Ones not committed yet come last.
changes_files() {
    [ -d "$1/changes" ] || return 0
    for f in "$1"/changes/*.md; do
        [ -f "$f" ] || continue
        t=$(git log -1 --diff-filter=A --format=%at -- "$f" 2>/dev/null || true)
        printf '%s %s\n' "${t:-9999999999}" "$f"
    done | LC_ALL=C sort -k1,1n -k2 | cut -d' ' -f2-
}

# True when the next release has notes: an "## Unreleased" section or a fragment.
changes_any() {
    grep -q '^## Unreleased' "$1/CHANGELOG.md" || [ -n "$(changes_files "$1")" ]
}

# CHANGELOG.md as it will be, printed: "## Unreleased" becomes "## HEADING" with the fragments'
# bullets after its own, or, without one, a new "## HEADING" section on top holds them.
changes_changelog() {
    RIVET_NOTES=$(changes_files "$1" | while IFS= read -r f; do sed '/^[[:space:]]*$/d' "$f"; done) \
        awk -v h="## $2" '
        function finish() {
            if (ENVIRON["RIVET_NOTES"] != "") {
                if (!body) print ""
                print ENVIRON["RIVET_NOTES"]
            }
            print ""
            sec = 0
        }
        sec && /^## / { finish() }
        sec && /^[[:space:]]*$/ { blank++; next }
        sec { for (; blank > 0; blank--) print ""; print; body = 1; next }
        !done && /^## / {
            done = 1
            if ($0 ~ /^## Unreleased/) { print h; sec = 1; blank = 0; next }
            print h; print ""; print ENVIRON["RIVET_NOTES"]; print ""
        }
        { print }
        END {
            if (sec) finish()
            else if (!done) { print h; print ""; print ENVIRON["RIVET_NOTES"] }
        }' "$1/CHANGELOG.md"
}

# Writes the version's section into CHANGELOG.md and deletes the fragments (git rm), for the
# caller to commit. Call it only when changes_any is true.
changes_apply() {
    changes_changelog "$1" "$2" >"$1/CHANGELOG.md.new"
    mv "$1/CHANGELOG.md.new" "$1/CHANGELOG.md"
    changes_files "$1" | while IFS= read -r f; do git rm -q -- "$f"; done
}

# Run as `rivet-dev changes`: the notes the next bump will write, with nothing changed.
if [ "${0##*/}" = changes.sh ]; then
    set -e
    cd "$(dirname "$0")/../.."
    . ./utilities/lib/apps.sh
    app_select "${RIVET_APP:-files}"
    if ! changes_any "$APP"; then
        echo "Nothing under \"## Unreleased\" in $APP/CHANGELOG.md or in $APP/changes/: bump would list the commit subjects since the last release."
        exit 0
    fi
    echo "$TITLE, next release:"
    echo
    changes_changelog "$APP" next | awk '$0 == "## next" { p = 1; next } p && /^## / { exit } p' | sed '/./,$!d'
fi
