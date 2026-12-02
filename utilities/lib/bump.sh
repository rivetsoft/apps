#!/bin/sh
# Bump the version for a new release.
#
#   utilities/rivet-dev bump [APP]            patch: 0.1.1 -> 0.1.2
#   utilities/rivet-dev bump [APP] minor      0.1.1 -> 0.2.0
#   utilities/rivet-dev bump [APP] major      0.1.1 -> 1.0.0
#   utilities/rivet-dev bump [APP] 0.3.0      an exact version
#
# APP is files (the default) or any app in ALL_APPS (utilities/lib/apps.sh); rivet-dev passes it as RIVET_APP.
# Updates the app's Cargo.toml and Cargo.lock, adds the release to the app metadata (Rivet
# Files), makes the CHANGELOG.md section from "## Unreleased" and the app's changes/ fragments
# (else from the commit messages since the app's last release tag), and commits it all as
# "Release <App> X.Y.Z".
# Edit the changelog afterwards if you like (then `git commit --amend -a --no-edit`),
# and publish with utilities/rivet-dev release --publish
set -e
cd "$(dirname "$0")/../.."
. ./utilities/lib/apps.sh
. ./utilities/lib/changes.sh
app_select "${RIVET_APP:-files}"
refuse_held

if [ -n "$(git status --porcelain)" ]; then
    echo "Commit your changes first." >&2
    exit 1
fi

OLD=$(app_version)
MAJOR=$(echo "$OLD" | cut -d. -f1)
MINOR=$(echo "$OLD" | cut -d. -f2)
PATCH=$(echo "$OLD" | cut -d. -f3)
case "${1:-patch}" in
    patch) NEW="$MAJOR.$MINOR.$((PATCH + 1))" ;;
    minor) NEW="$MAJOR.$((MINOR + 1)).0" ;;
    major) NEW="$((MAJOR + 1)).0.0" ;;
    [0-9]*.[0-9]*.[0-9]*) NEW="$1" ;;
    *) echo "Usage: utilities/rivet-dev bump [APP] [patch|minor|major|X.Y.Z]  (APP: $ALL_APPS)" >&2; exit 1 ;;
esac
TAG="$TAG_PREFIX$NEW"
if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null; then
    echo "$TAG already exists." >&2
    exit 1
fi

# Cargo.toml: only the package's own version line (the first one).
sed -i "0,/^version = \"$OLD\"/s//version = \"$NEW\"/" "$APP/Cargo.toml"
# Cargo.lock: record the new version without touching any dependency.
cargo update --workspace --offline >/dev/null 2>&1 || cargo update --workspace >/dev/null

# CHANGELOG: "## Unreleased" and the fragments in $APP/changes/ become this version's section,
# and the fragments are deleted (utilities/lib/changes.sh); without either, a new section is made
# from the commit subjects since the last tag.
if changes_any "$APP"; then
    changes_apply "$APP" "$NEW"
else
    # The app's own last release (other apps' tags don't count).
    LAST=$(git describe --tags --abbrev=0 --match "$TAG_PREFIX[0-9]*" 2>/dev/null || true)
    RANGE=${LAST:+$LAST..}HEAD
    # Only this app's changes: commits that touched its folder or the shared crates, without
    # release and AUR-workflow commits, and without the ones named for another app ("Rivet Edit:
    # …", "Rivet Terminal, and …") even when they touched a shared crate.
    OTHERS=$(for a in $ALL_APPS; do (app_select "$a"; [ "$APP_ID" = "${RIVET_APP:-files}" ] || printf '%s|' "$TITLE"); done)
    OTHERS=${OTHERS%|}
    NOTES=$(git log --no-merges --format='%s' $RANGE -- "$APP" crates ":(exclude)$APP/packaging/aur" \
        | grep -vE '^(Release |aur: )' \
        | grep -vE "^($OTHERS)([^A-Za-z]|$)" \
        | sed 's/^/- /' || true)
    [ -n "$NOTES" ] || NOTES="- Maintenance release"
    {
        sed -n '1,2p' "$APP/CHANGELOG.md"
        printf '## %s\n\n%s\n\n' "$NEW" "$NOTES"
        sed -n '3,$p' "$APP/CHANGELOG.md"
    } > "$APP/CHANGELOG.md.new"
    mv "$APP/CHANGELOG.md.new" "$APP/CHANGELOG.md"
fi

# App metadata (software centers show these): add this release at the top of <releases>.
META=$APP/packaging/flatpak/io.github.rivetsoft.rivet-files.metainfo.xml
if [ -f "$META" ] && ! grep -q "<release version=\"$NEW\"" "$META"; then
    sed -i "0,/<releases>/s//<releases>\n    <release version=\"$NEW\" date=\"$(date +%Y-%m-%d)\"\/>/" "$META"
fi

git add "$APP/Cargo.toml" Cargo.lock "$APP/CHANGELOG.md"
[ -f "$META" ] && git add "$META"
if [ "$APP_ID" = files ]; then
    git commit -q -m "Release $NEW"
else
    git commit -q -m "Release $TITLE $NEW"
fi
echo "Bumped $TITLE $OLD -> $NEW and committed. Review $APP/CHANGELOG.md; once it is on main, utilities/rivet-dev ship $APP_ID (docs/releasing.md)."
