#!/bin/sh
# Sets up the OBS project from this folder, through OBS's API with curl (docs/obs.md):
#
#   OBS_PASSWORD=… sh packaging/obs/setup.sh [meta] [config] [packages] [token]
#
#   meta       the project's repositories, from _meta
#   config     the project's config, from _config
#   packages   one package per folder in packaging/debian, each with _service (PKG its name),
#              which is put there again when it differs; the package's other sources stay
#   token      a runservice token for the OBS workflow, put in the OBS_TOKEN secret of
#              rivetsoft/apps with gh; passed over when that secret and a token made by this
#              script are both there already
#
# With no step named, it does all four. Every step can run again. OBS_USER is the account
# (ulinaaron by default) and OBS_PASSWORD its password, read from the environment, written only
# to a curl config readable by you alone that is deleted when the script ends, and never
# printed; nor is the token. OBS_PROJECT is the project (home:ulinaaron:rivetsoft), OBS_API the
# server and GITHUB_REPO the repository the secret goes to (rivetsoft/apps).
set -eu
HERE=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
API=${OBS_API:-https://api.opensuse.org}
PROJECT=${OBS_PROJECT:-home:ulinaaron:rivetsoft}
OBS_USER=${OBS_USER:-ulinaaron}
REPO=${GITHUB_REPO:-rivetsoft/apps}
TOKEN_NAME="GitHub $REPO obs.yml"
[ -n "${OBS_PASSWORD:-}" ] || { echo "Set OBS_PASSWORD to $OBS_USER's OBS password (docs/obs.md)." >&2; exit 2; }

rc=$(umask 077 && mktemp)
trap 'rm -f "$rc"' EXIT INT TERM
# curl's config quoting: a backslash or a double quote in the password is escaped.
printf 'user = "%s:%s"\n' "$OBS_USER" "$(printf '%s' "$OBS_PASSWORD" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g')" > "$rc"

api() {
    curl -fsS --proto '=https' -K "$rc" "$@"
}

meta() {
    sed "s/name=\"home:ulinaaron:rivetsoft\"/name=\"$PROJECT\"/" "$HERE/_meta" | api -X PUT -T - "$API/source/$PROJECT/_meta" > /dev/null
    echo "$PROJECT: repositories set from packaging/obs/_meta"
}

config() {
    api -X PUT -T "$HERE/_config" "$API/source/$PROJECT/_config" > /dev/null
    echo "$PROJECT: config set from packaging/obs/_config"
}

packages() {
    [ -d "$ROOT/packaging/debian" ] || { echo "No packaging/debian beside packaging/obs: run this from a whole checkout of rivetsoft/apps." >&2; exit 1; }
    have=$(api "$API/source/$PROJECT" | sed -n 's/.*<entry name="\([^"]*\)".*/\1/p')
    for d in "$ROOT"/packaging/debian/*/; do
        n=$(basename "$d")
        title=$(sed -n 's/^Description: //p' "$d/control" | head -n 1 | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g')
        printf '<package name="%s" project="%s">\n  <title>%s</title>\n  <description>Built from github.com/rivetsoft/apps (docs/obs.md).</description>\n</package>\n' "$n" "$PROJECT" "$title" |
            api -X PUT -T - "$API/source/$PROJECT/$n/_meta" > /dev/null
        want=$(sed "s/PKG/$n/g" "$HERE/_service")
        if printf '%s\n' "$have" | grep -qx "$n" && [ "$(api "$API/source/$PROJECT/$n/_service" 2>/dev/null)" = "$want" ]; then
            echo "$n: there already"
            continue
        fi
        printf '%s\n' "$want" | api -X PUT -T - "$API/source/$PROJECT/$n/_service?comment=Fetch+the+sources+from+the+obs+release" > /dev/null
        echo "$n: _service set"
    done
}

token() {
    command -v gh > /dev/null || { echo "The token step needs gh, signed in to GitHub." >&2; exit 1; }
    # Tokens this script made before, by their description.
    old=$(api "$API/person/$OBS_USER/token" | grep -F "description=\"$TOKEN_NAME\"" | sed -n 's/.* id="\([0-9]*\)".*/\1/p')
    if [ -n "$old" ] && gh secret list -R "$REPO" | cut -f1 | grep -qx OBS_TOKEN; then
        echo "OBS_TOKEN: there already, with a runservice token on OBS"
        return 0
    fi
    # One token only: any made before go, since the secret holding them is gone.
    for id in $old; do api -X DELETE "$API/person/$OBS_USER/token/$id" > /dev/null; done
    desc=$(printf '%s' "$TOKEN_NAME" | sed -e 's/ /+/g' -e 's#/#%2F#g')
    api -X POST "$API/person/$OBS_USER/token?operation=runservice&description=$desc" |
        sed -n 's/.*<data name="token">\([^<]*\)<\/data>.*/\1/p' | {
            read -r t || { echo "OBS made no token." >&2; exit 1; }
            printf '%s' "$t" | gh secret set OBS_TOKEN -R "$REPO"
        }
    echo "OBS_TOKEN: a new runservice token, set on $REPO"
}

[ $# -gt 0 ] || set -- meta config packages token
for step in "$@"; do
    case "$step" in
        meta) meta ;;
        config) config ;;
        packages) packages ;;
        token) token ;;
        *) echo "usage: OBS_PASSWORD=… sh packaging/obs/setup.sh [meta] [config] [packages] [token]" >&2; exit 2 ;;
    esac
done
