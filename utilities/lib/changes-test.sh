#!/bin/sh
# Tests for changelog fragments (utilities/lib/changes.sh), in a throwaway repository.
#
#   sh utilities/lib/changes-test.sh
set -e
LIB=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
. "$LIB/changes.sh"
T=$(mktemp -d "${TMPDIR:-/tmp}/rivet-changes-test.XXXXXX")
trap 'rm -rf "$T"' EXIT
cd "$T"
git init -q
git config user.name "Rivet changes test"
git config user.email "changes-test@rivetsoft.invalid"
fails=0

# commit DATE FILE TEXT: adds FILE in a commit dated DATE.
commit() {
    mkdir -p "$(dirname "$2")"
    printf '%s\n' "$3" >"$2"
    git add "$2"
    git commit -q --date="$1" -m "add $2"
}
# expect NAME EXPECTED ACTUAL
expect() {
    if [ "$2" = "$3" ]; then
        echo "ok   $1"
    else
        echo "FAIL $1"
        printf -- '--- expected\n%s\n--- got\n%s\n' "$2" "$3"
        fails=$((fails + 1))
    fi
}

A=apps/rivet-a
commit "2026-11-01T10:00:00Z" $A/CHANGELOG.md "# Changelog

## Unreleased

- Already here.

## 0.1.0

- First."
commit "2026-11-03T10:00:00Z" $A/changes/aaa.md "- Added last."
commit "2026-11-02T10:00:00Z" $A/changes/zzz.md "- Added first,
  over two lines."
commit "2026-11-02T10:00:00Z" $A/changes/mmm.md "
- Same day as zzz, sorted by name.

- And a second bullet."
printf '%s\n' "- Not committed yet." >$A/changes/new.md

expect "order: commit date, then name, uncommitted last" \
"$A/changes/mmm.md
$A/changes/zzz.md
$A/changes/aaa.md
$A/changes/new.md" "$(changes_files $A)"
rm $A/changes/new.md

expect "Unreleased bullets first, then fragments" "# Changelog

## 0.2.0

- Already here.
- Same day as zzz, sorted by name.
- And a second bullet.
- Added first,
  over two lines.
- Added last.

## 0.1.0

- First." "$(changes_changelog $A 0.2.0)"

changes_apply $A 0.2.0
expect "apply deletes the fragments, staged" "D  $A/changes/aaa.md
D  $A/changes/mmm.md
D  $A/changes/zzz.md" "$(git status --porcelain -- $A/changes)"
git commit -q -am "Release"
expect "nothing left after the release" "" "$(changes_files $A; changes_any $A && echo any)"

B=apps/rivet-b
commit "2026-11-01T10:00:00Z" $B/CHANGELOG.md "# Changelog

## 0.1.0

- First."
expect "no Unreleased and no fragments: nothing" "" "$(changes_any $B && echo any)"
commit "2026-11-02T10:00:00Z" $B/changes/one.md "- Only a fragment."
expect "no Unreleased: a new section on top" "# Changelog

## 0.2.0

- Only a fragment.

## 0.1.0

- First." "$(changes_changelog $B 0.2.0)"

C=apps/rivet-c
commit "2026-11-01T10:00:00Z" $C/CHANGELOG.md "# Changelog

## Unreleased

- Already here."
expect "Unreleased alone, last in the file" "# Changelog

## 0.1.0

- Already here." "$(changes_changelog $C 0.1.0)"

[ "$fails" = 0 ] || { echo "$fails failed"; exit 1; }
echo "All changelog fragment tests passed."
